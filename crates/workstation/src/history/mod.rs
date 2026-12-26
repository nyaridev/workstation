//! History: a repo's git overview in a panel at the window's side, read a page at a time so a big repo opens as fast as
//! a small one: the branch and file list first, then the shown files' diffs and the first commits, each as it arrives.
//! Reads only; it never fetches.

mod commits;
mod diff;
mod diff_view;
mod overview;

// ── Imports ───────────────────────────────
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use iro_ui::Sheet;
use iro_ui::rune::Tx;
use workstation_core::git::{self, Commit, FileDiff, Overview};

use crate::app::App;
use crate::{panels, projects};

pub use diff_view::Copies;
pub use overview::view;

// ── Constants ─────────────────────────────
/// Files and commits shown at first, and added by each "Load more".
const PAGE: usize = 20;
/// How long it waits for every part, so the panel fills once instead of jumping; after that a big repo shows what it
/// has.
const WAIT: Duration = Duration::from_millis(700);

// ── State ─────────────────────────────────
/// The panel open on a repo, by its path in the workstation (a project, or a repo folder inside one).
pub struct State {
    path: String,
    name: String,
    pub overview: Option<Overview>,
    pub diffs: HashMap<String, FileDiff>,
    pub commits: Option<Vec<Commit>>,
    /// How many of the files show.
    shown: usize,
    loading_commits: bool,
    error: Option<String>,
    /// The files showing their diff, by path.
    pub open: Vec<String>,
    /// Changes with each repo and each refresh, so answers for an older one are dropped.
    reading: u64,
    /// When it opened; `None` until the next poll.
    since: Option<f64>,
    /// It waited long enough for the parts still being read.
    pub late: bool,
}

// ── Private helpers ───────────────────────
fn next_reading() -> u64 {
    static LAST: AtomicU64 = AtomicU64::new(0);
    LAST.fetch_add(1, Ordering::Relaxed)
}

/// Runs `work` on the panel's repo; `done` gets its answer while the panel still shows what it was read for.
fn read<T: Send + 'static>(
    s: &mut App,
    name: &'static str,
    work: impl FnOnce(&std::path::Path) -> Result<T, String> + Send + 'static,
    done: impl FnOnce(&mut App, T) + Send + 'static,
) {
    let (Some(panel), Some(root)) = (&s.history, projects::root(s)) else { return };
    let (path, reading) = (panel.path.clone(), panel.reading);
    let work = move |_| work(&projects::repo_at(&root, &path)?);
    s.jobs.run(name, work, move |s, answer, _| {
        let Some(panel) = s.history.as_mut().filter(|panel| panel.reading == reading) else { return };
        match answer {
            Ok(answer) => done(s, answer),
            Err(error) => (panel.error, panel.loading_commits) = (Some(error), false),
        }
    });
}

fn read_diffs(s: &mut App, files: Vec<String>) {
    if files.is_empty() {
        return;
    }
    let work = move |repo: &std::path::Path| Ok(git::diffs(repo, &files));
    read(s, "git diffs", work, |s, found| {
        if let Some(panel) = &mut s.history {
            panel.diffs.extend(found.into_iter().map(|diff| (diff.path.clone(), diff)));
        }
    });
}

// ── Public API ────────────────────────────
impl State {
    pub fn new(path: String, name: String) -> State {
        State {
            path,
            name,
            overview: None,
            diffs: HashMap::new(),
            commits: None,
            shown: PAGE,
            loading_commits: false,
            error: None,
            open: Vec::new(),
            reading: next_reading(),
            since: None,
            late: false,
        }
    }
}

/// Opens the git overview of the repo at `path`, named `name`.
pub fn open(s: &mut App, path: String, name: String) {
    s.history = Some(State::new(path, name));
    refresh(s);
}

/// Reads again as much as is on screen: the button, or the window coming back to the front.
pub fn refresh(s: &mut App) {
    let Some(panel) = &mut s.history else { return };
    panel.reading = next_reading();
    let (files, commits) = (panel.shown, panel.commits.as_ref().map_or(PAGE, |c| c.len().max(PAGE)));
    let overview = |repo: &std::path::Path| {
        git::overview(repo).ok_or_else(|| "git couldn't read this repo. Is git installed?".to_string())
    };
    read(s, "git overview", overview, move |s, found| {
        let changed = found.changes.iter().take(files).map(|change| change.path.clone()).collect();
        if let Some(panel) = &mut s.history {
            (panel.overview, panel.error) = (Some(found), None);
        }
        read_diffs(s, changed);
        read(
            s,
            "git commits",
            move |repo| Ok(git::commits(repo, 0, commits)),
            |s, page| {
                if let Some(panel) = &mut s.history {
                    (panel.commits, panel.loading_commits) = (Some(page), false);
                }
            },
        );
    });
}

/// Shows the next page of files and reads their diffs.
fn more_files(s: &mut App) {
    let Some(panel) = &mut s.history else { return };
    let Some(overview) = &panel.overview else { return };
    let next = overview.changes.iter().skip(panel.shown).take(PAGE).map(|change| change.path.clone()).collect();
    panel.shown += PAGE;
    read_diffs(s, next);
}

/// Reads the next page of commits.
fn more_commits(s: &mut App) {
    let Some(panel) = &mut s.history else { return };
    let Some(have) = panel.commits.as_ref().map(Vec::len) else { return };
    panel.loading_commits = true;
    read(
        s,
        "git commits",
        move |repo| Ok(git::commits(repo, have, PAGE)),
        |s, page| {
            if let Some(panel) = &mut s.history {
                panel.loading_commits = false;
                panel.commits.get_or_insert_default().extend(page);
            }
        },
    );
}

/// Stops waiting for a slow repo, and ends the copy buttons' checks; says whether the panel changed.
pub fn poll(s: &mut App, now: f64, tx: &mut Tx) -> bool {
    let shown = s.copies.len();
    s.copies.retain(|_, copy| !copy.poll(now));
    let copied = s.copies.len() != shown;
    let Some(panel) = &mut s.history else { return copied };
    if panel.late {
        return copied;
    }
    let wait = WAIT.as_secs_f64() - (now - *panel.since.get_or_insert(now));
    if wait > 0.0 {
        tx.wake_after(Duration::from_secs_f64(wait));
        return copied;
    }
    panel.late = true;
    true
}

/// The panel's frame: its place, width and close button.
fn sheet<'a>(s: &App, title: &str) -> Sheet<'a> {
    let sheet = Sheet::new("history", true).title(title).close_label("Close the git overview");
    panels::resizable(sheet, s, "history", 560.0).on_close(|s: &mut App| s.history = None)
}
