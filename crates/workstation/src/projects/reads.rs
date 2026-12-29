//! Reads: keeps the git badges current without running git in every repo each time. A few repos are read at a time, the
//! ones on screen first; the rest are read once, then again when they scroll into view or "Has changes" needs them all.

// ── Imports ───────────────────────────────
use std::collections::{BTreeSet, HashSet};

use workstation_core::{git, paths};

use super::filter::Statuses;
use crate::app::App;

// ── Constants ─────────────────────────────
/// The most repos in one go: what scrolls into view waits for the ones being read.
const BATCH: usize = 32;

// ── State ─────────────────────────────────
#[derive(Default)]
pub struct Reads {
    /// Projects and folders that may have changed since they were read, by path.
    due: BTreeSet<String>,
    /// The ones read before.
    read: HashSet<String>,
    /// The projects on screen.
    on_screen: Vec<String>,
    running: bool,
}

impl Reads {
    /// The next ones to read, taken off what's due; none while some are being read. `all` asks for every one that's due.
    fn take(&mut self, all: bool) -> Vec<String> {
        if self.running {
            return Vec::new();
        }
        // A folder or a suite's repo is on screen with the project it's in.
        let mut next: Vec<String> = self
            .due
            .iter()
            .filter(|path| self.on_screen.iter().any(|top| path.starts_with(top)))
            .take(BATCH)
            .cloned()
            .collect();
        if next.is_empty() {
            next = self.due.iter().filter(|path| all || !self.read.contains(*path)).take(BATCH).cloned().collect();
        }
        for path in &next {
            self.due.remove(path);
            self.read.insert(path.clone());
        }
        self.running = !next.is_empty();
        next
    }
}

// ── Public API ────────────────────────────
/// Everything may have changed: the window came to the front, or a scan ended.
pub fn all_due(s: &mut App) {
    let list = &mut s.projects;
    let projects = list.scan.iter().flat_map(|scan| &scan.projects);
    // Repo folders inside homes (a game home's `game/`) get badges too.
    let paths =
        projects.flat_map(|p| std::iter::once(&p.path).chain(p.folders.iter().filter(|f| f.repo).map(|f| &f.path)));
    list.reads.due = paths.cloned().collect();
    let due = &list.reads.due;
    list.reads.read.retain(|path| due.contains(path));
    list.git.retain(|path, _| due.contains(path));
    next(s);
}

/// These projects are on screen now.
pub fn on_screen(s: &mut App, projects: Vec<String>) {
    s.projects.reads.on_screen = projects;
    next(s);
}

/// Reads the next few, then the ones after them, until nothing wanted is due.
pub fn next(s: &mut App) {
    let Some(root) = s.projects.root.clone() else { return };
    let batch = s.projects.reads.take(s.projects.filters.changed);
    if batch.is_empty() {
        return;
    }
    let (asked, wanted) = (root.clone(), batch.clone());
    let work = move |_| {
        // A folder gone since the scan is left out; the next scan drops it.
        let found = wanted.into_iter().filter_map(|path| Some((path.clone(), paths::folder_of(&root, &path).ok()?)));
        Ok(git::statuses(found.collect()))
    };
    s.jobs.run("git status", work, move |s, statuses, tx| {
        if s.projects.root == Some(asked) && !came(s, batch, statuses) {
            tx.live_only();
        }
    });
}

/// Shows what was read and reads the next ones; says whether a badge changed. They stay as they are when the read
/// crashed.
pub(super) fn came(s: &mut App, batch: Vec<String>, statuses: Result<Statuses, String>) -> bool {
    let mut changed = false;
    if let Ok(mut statuses) = statuses {
        for path in batch {
            let now = statuses.remove(&path);
            changed |= s.projects.git.get(&path) != now.as_ref();
            match now {
                Some(status) => _ = s.projects.git.insert(path, status),
                None => _ = s.projects.git.remove(&path),
            }
        }
    }
    s.projects.reads.running = false;
    next(s);
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn due(paths: &[&str]) -> Reads {
        Reads { due: paths.iter().map(ToString::to_string).collect(), ..Reads::default() }
    }

    #[test]
    fn what_is_on_screen_comes_first_then_what_was_never_read() {
        let mut reads = due(&["games/a/", "games/b/game/", "tools/c/"]);
        reads.on_screen = vec!["games/b/".into()];
        assert_eq!(reads.take(false), ["games/b/game/"], "a home's repo is on screen with it");
        assert_eq!(reads.take(true), Vec::<String>::new(), "one batch at a time");
        reads.running = false;
        assert_eq!(reads.take(false), ["games/a/", "tools/c/"]);
    }

    #[test]
    fn repos_out_of_sight_are_read_again_only_when_asked_for() {
        let mut reads = due(&["tools/a/", "tools/b/"]);
        reads.take(false);
        reads.running = false;
        reads.due = ["tools/a/", "tools/b/"].map(String::from).into();
        assert!(reads.take(false).is_empty());
        reads.on_screen = vec!["tools/b/".into()];
        assert_eq!(reads.take(false), ["tools/b/"]);
        reads.running = false;
        assert_eq!(reads.take(true), ["tools/a/"], "the changes filter needs them all");
    }

    #[test]
    fn many_repos_are_read_a_batch_at_a_time() {
        let paths: Vec<String> = (0..BATCH + 1).map(|i| format!("tools/{i}/")).collect();
        let mut reads = due(&paths.iter().map(String::as_str).collect::<Vec<_>>());
        assert_eq!(reads.take(false).len(), BATCH);
        reads.running = false;
        assert_eq!(reads.take(false).len(), 1);
    }
}
