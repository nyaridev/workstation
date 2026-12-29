//! Find: walks a workstation for what the rules take, with how much each holds. Git has the last word: what a repo tracks is
//! never listed, and what may hold unsaved work says so. It looks at every file, often millions, so what's done for each
//! one is kept to the least, and git is asked while the walk still runs.

// ── Imports ───────────────────────────────
use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, PoisonError};

use super::rules::{Kind, Names, Rule};
use crate::git;
use crate::scan::FILE_NAME as PROJECT_FILE;
use crate::walk::walk;

// ── Constants ─────────────────────────────
/// The workstation's installed tools: what looks left over in there is part of a tool in use.
const TOOLS: &str = "_toolchains";
/// The file that marks a cache, and how it starts.
const TAG: (&str, &[u8]) = ("CACHEDIR.TAG", b"Signature: 8a477f597d28d172789f06886806bc55");
/// The whole search, in the parts its progress is counted in: enough to split between the deepest folders.
const WHOLE: u64 = 1 << 60;
/// What Cargo leaves in a folder it builds into.
const CARGO: &str = ".rustc_info.json";
/// An installed Python environment. Only its own rule knows whether it can be made again, and what's in it belongs to it.
const PYTHON_ENV: &str = "pyvenv.cfg";

// ── Types ─────────────────────────────────
/// Why something needs a look before it goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Warning {
    /// A worktree with this many files changed since its last commit.
    Uncommitted(usize),
    /// A worktree with this many commits on no branch.
    Loose(usize),
    /// A worktree someone locked, as a tool working in it does.
    Locked,
    /// There's a Git repo inside, which may hold work that's nowhere else.
    Repo,
    /// Git couldn't say whether the repo needs it.
    Unknown,
}

/// Something that can be removed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    /// From the workstation's root, with forward slashes; a folder's ends with one.
    pub path: String,
    /// The [`Rule`] that took it.
    pub rule: String,
    pub bytes: u64,
    pub worktree: bool,
    pub warning: Option<Warning>,
}

/// Something found, while its insides are still being added up.
struct Found {
    path: PathBuf,
    rule: usize,
    folder: bool,
    /// The repo around it.
    repo: Option<Arc<Path>>,
    bytes: AtomicU64,
    holds_repo: AtomicBool,
}

/// A folder to look in.
struct Folder {
    path: PathBuf,
    repo: Option<Arc<Path>>,
    /// What it's a part of: nothing in there is looked for any more, only added up.
    found: Option<Arc<Found>>,
}

/// One thing to do; doing it can lead to more.
enum Task {
    Look(Folder),
    /// Ask git what a repo tracks.
    Tracked(Arc<Path>),
    /// Ask git what only a worktree holds.
    Unsaved(Arc<Found>),
}

/// What one thread saw.
#[derive(Default)]
struct Seen {
    found: Vec<Arc<Found>>,
    /// The files each repo tracks, sorted; `None` when git couldn't say.
    tracked: Vec<(Arc<Path>, Option<Vec<String>>)>,
    worktrees: Vec<Checked>,
}

/// A find with why it needs a look.
type Checked = (Arc<Found>, Option<Warning>);

/// What a whole search shares.
struct Search<'a> {
    root: &'a Path,
    rules: &'a [Rule],
    names: Names<'a>,
    /// The repos git was asked about.
    repos: Mutex<HashSet<Arc<Path>>>,
    /// How much of [`WHOLE`] is done, and the last percent told.
    done: AtomicU64,
    percent: AtomicU64,
    tell: &'a (dyn Fn(f32) + Sync),
}

// ── Private helpers ───────────────────────
fn found(path: PathBuf, rule: usize, folder: bool, repo: Option<Arc<Path>>) -> Arc<Found> {
    Arc::new(Found { path, rule, folder, repo, bytes: AtomicU64::new(0), holds_repo: AtomicBool::new(false) })
}

/// Where the `.git` file of a linked worktree points; `None` for a submodule's, which points into its repo's modules.
fn worktree_dir(folder: &Path) -> Option<PathBuf> {
    let text = fs::read_to_string(folder.join(".git")).ok()?;
    let dir = text.strip_prefix("gitdir:")?.trim().replace('\\', "/");
    dir.contains("/worktrees/").then(|| folder.join(dir))
}

fn is_tagged(folder: &Path) -> bool {
    let mut start = [0; TAG.1.len()];
    fs::File::open(folder.join(TAG.0)).is_ok_and(|mut file| file.read_exact(&mut start).is_ok()) && start == TAG.1
}

/// Adds up a folder that's part of something found.
fn add_up(folder: &Path, found: &Arc<Found>, more: &mut Vec<Task>) {
    // One that can't be read counts as empty: the rest still shows.
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    // Added to the find once: a counter every thread writes to for every file is slower than reading them.
    let mut bytes = 0;
    for entry in entries {
        let Ok(kind) = entry.file_type() else { continue };
        if entry.file_name() == ".git" && *folder != *found.path {
            found.holds_repo.store(true, Relaxed);
        }
        // Links, Windows junctions among them, are neither: what they lead to stays where it is.
        if kind.is_dir() {
            more.push(Task::Look(Folder { path: entry.path(), repo: None, found: Some(found.clone()) }));
        } else if kind.is_file() {
            bytes += entry.metadata().map_or(0, |m| m.len());
        }
    }
    found.bytes.fetch_add(bytes, Relaxed);
}

impl Search<'_> {
    fn first(&self, kind: Kind) -> Option<usize> {
        self.rules.iter().position(|rule| rule.on && rule.kind == kind)
    }

    /// Looks in one folder: finds what the rules take and hands on the rest.
    fn look(&self, mut folder: Folder, more: &mut Vec<Task>, seen: &mut Seen) {
        if let Some(found) = &folder.found {
            return add_up(&folder.path, found, more);
        }
        let mut entries: Vec<(OsString, bool)> = Vec::new();
        let (mut git, mut python, mut cargo, mut tag) = (None, false, false, false);
        for entry in fs::read_dir(&folder.path).into_iter().flatten().flatten() {
            let Ok(kind) = entry.file_type() else { continue };
            if !kind.is_dir() && !kind.is_file() {
                continue;
            }
            let name = entry.file_name();
            match name.to_str() {
                Some(".git") => {
                    git = Some(kind);
                    continue;
                }
                Some(PYTHON_ENV) => python = true,
                Some(CARGO) => cargo = true,
                Some(name) if name == TAG.0 => tag = true,
                _ => {}
            }
            entries.push((name, kind.is_dir()));
        }
        if python {
            return;
        }

        let worktree = git.is_some_and(|kind| kind.is_file()) && worktree_dir(&folder.path).is_some();
        let taken = match (worktree, cargo, tag && is_tagged(&folder.path)) {
            (true, ..) => self.first(Kind::Worktree),
            (_, true, _) => self.first(Kind::Cargo),
            (.., true) => self.first(Kind::Tagged),
            _ => None,
        };
        if let Some(rule) = taken.filter(|_| folder.path != self.root) {
            let whole = found(folder.path.clone(), rule, true, folder.repo.clone());
            self.keep(whole.clone(), seen, more);
            return add_up(&folder.path, &whole, more);
        }
        if git.is_some() {
            folder.repo = Some(folder.path.as_path().into());
        }

        let names = || entries.iter().filter_map(|(name, _)| name.to_str());
        for (name, inner) in &entries {
            let known = name.to_str();
            if known == Some(TOOLS) && folder.path == self.root {
                continue;
            }
            let taken = known.and_then(|name| self.names.rule(name, names));
            if taken.is_none() && !inner {
                continue;
            }
            let path = folder.path.join(name);
            // Whatever it's called, a project isn't left over.
            let taken = taken.filter(|_| !inner || !path.join(PROJECT_FILE).exists());
            let whole = taken.map(|rule| found(path.clone(), rule, *inner, folder.repo.clone()));
            if let Some(whole) = &whole {
                self.keep(whole.clone(), seen, more);
            }
            if *inner {
                more.push(Task::Look(Folder { path, repo: folder.repo.clone(), found: whole }));
            } else if let Some(whole) = whole {
                whole.bytes.store(path.metadata().map_or(0, |m| m.len()), Relaxed);
            }
        }
    }

    /// Keeps a find, and has git asked what it has to say on it.
    fn keep(&self, found: Arc<Found>, seen: &mut Seen, more: &mut Vec<Task>) {
        if self.rules[found.rule].kind == Kind::Worktree {
            return more.push(Task::Unsaved(found));
        }
        if let Some(repo) = &found.repo
            && self.repos.lock().unwrap_or_else(PoisonError::into_inner).insert(repo.clone())
        {
            more.push(Task::Tracked(repo.clone()));
        }
        seen.found.push(found);
    }

    /// Does a task that is `share` of the whole search, and splits that between the ones it leads to. How many folders
    /// there are isn't known before the end; like this the progress only goes up, and ends at all of it.
    fn work(&self, (task, share): (Task, u64), more: &mut Vec<(Task, u64)>, seen: &mut Seen) {
        let mut next = Vec::new();
        self.run(task, &mut next, seen);
        let part = share.checked_div(next.len() as u64).unwrap_or(0);
        let done = share - part * next.len() as u64;
        more.extend(next.into_iter().map(|task| (task, part)));
        if done > 0 {
            let percent = (self.done.fetch_add(done, Relaxed) + done) / (WHOLE / 100);
            if percent > self.percent.fetch_max(percent, Relaxed) {
                (self.tell)(percent as f32 / 100.0);
            }
        }
    }

    fn run(&self, task: Task, more: &mut Vec<Task>, seen: &mut Seen) {
        match task {
            Task::Look(folder) => self.look(folder, more, seen),
            Task::Tracked(repo) => {
                let files = git::tracked(&repo);
                seen.tracked.push((repo, files));
            }
            Task::Unsaved(found) => {
                let warning = unsaved(&found.path);
                seen.worktrees.push((found, warning));
            }
        }
    }
}

/// What a worktree holds that its repo doesn't.
fn unsaved(worktree: &Path) -> Option<Warning> {
    if worktree_dir(worktree).is_some_and(|dir| dir.join("locked").exists()) {
        return Some(Warning::Locked);
    }
    match git::unsaved(worktree) {
        None => Some(Warning::Unknown),
        Some((0, 0)) => None,
        Some((0, commits)) => Some(Warning::Loose(commits)),
        Some((files, _)) => Some(Warning::Uncommitted(files)),
    }
}

/// `path` from `base`, with forward slashes, and one at the end of a folder.
fn from(base: &Path, path: &Path, folder: bool) -> String {
    let path = path.strip_prefix(base).unwrap_or(path).to_string_lossy().replace('\\', "/");
    if folder { path + "/" } else { path }
}

/// What's left of a repo's finds once git has had its say: the files it tracks, sorted, or `None` when it couldn't.
fn asked(repo: Option<&Path>, tracked: Option<&[String]>, rules: &[Rule], finds: Vec<Arc<Found>>) -> Vec<Checked> {
    let kind = |found: &Found| rules[found.rule].kind;
    let inside = |found: &Found| found.holds_repo.load(Relaxed).then_some(Warning::Repo);
    let (Some(repo), Some(tracked)) = (repo, tracked) else {
        let kept = finds.into_iter().filter(|found| kind(found) != Kind::Ignored);
        return kept.map(|f| (f.clone(), if repo.is_some() { Some(Warning::Unknown) } else { inside(&f) })).collect();
    };
    let of = |found: &Found| from(repo, &found.path, found.folder);
    let built: Vec<String> = finds.iter().filter(|found| kind(found) == Kind::Ignored).map(|found| of(found)).collect();
    let ignored = if built.is_empty() { Vec::new() } else { git::ignored(repo, &built) };
    let kept = finds.into_iter().filter(|found| {
        let path = of(found);
        // They're sorted, so what's inside a folder comes right where its own name would.
        let next = tracked.get(tracked.partition_point(|file| *file < path));
        let needed = next.is_some_and(|file| *file == path || found.folder && file.starts_with(&path));
        !needed && (kind(found) != Kind::Ignored || ignored.contains(&path))
    });
    kept.map(|found| (found.clone(), inside(&found))).collect()
}

/// Whether something else would be lost with `item` than when it was found.
pub(super) fn changed(full: &Path, item: &Item) -> bool {
    item.worktree && unsaved(full) != item.warning
}

// ── Public API ────────────────────────────
/// Everything in the workstation at `root` that the rules that are on take, the largest first. `tell` hears how much of
/// the search is done, from 0 to 1, from any thread and at most once for each percent.
pub fn find(root: &Path, rules: &[Rule], tell: &(dyn Fn(f32) + Sync)) -> Vec<Item> {
    let search = Search {
        root,
        rules,
        names: Names::new(rules),
        repos: Mutex::default(),
        done: AtomicU64::new(0),
        percent: AtomicU64::new(0),
        tell,
    };
    let start = Folder { path: root.to_path_buf(), repo: None, found: None };
    let seen = walk(vec![(Task::Look(start), WHOLE)], |task, more, seen: &mut Seen| search.work(task, more, seen));

    let (mut repos, mut tracked, mut worktrees) = (HashMap::<_, Vec<_>>::new(), HashMap::new(), Vec::new());
    for seen in seen {
        for found in seen.found {
            repos.entry(found.repo.clone()).or_default().push(found);
        }
        tracked.extend(seen.tracked);
        worktrees.extend(seen.worktrees);
    }
    let others = walk(repos.into_iter().collect(), |(repo, finds), _, kept: &mut Vec<Checked>| {
        let tracked = repo.as_ref().and_then(|repo| tracked.get(repo)?.as_deref());
        kept.extend(asked(repo.as_deref(), tracked, rules, finds));
    });

    let mut items: Vec<Item> = others
        .into_iter()
        .flatten()
        .chain(worktrees)
        .map(|(found, warning)| Item {
            path: from(root, &found.path, found.folder),
            rule: rules[found.rule].id.clone(),
            bytes: found.bytes.load(Relaxed),
            worktree: rules[found.rule].kind == Kind::Worktree,
            warning,
        })
        .collect();
    items.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.path.cmp(&b.path)));
    items
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::super::rules;
    use super::*;
    use crate::settings::{Cleanup, Own};
    use crate::testing::Temp;

    fn find(root: &Path, rules: &[Rule]) -> Vec<Item> {
        super::find(root, rules, &|_| {})
    }

    fn paths(items: &[Item]) -> Vec<&str> {
        let mut paths: Vec<&str> = items.iter().map(|item| item.path.as_str()).collect();
        paths.sort();
        paths
    }

    fn git(dir: &Path, args: &[&str]) {
        let who = ["-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false"];
        let done = Command::new("git").args(who).args(args).current_dir(dir).output().unwrap();
        assert!(done.status.success(), "{args:?}: {}", String::from_utf8_lossy(&done.stderr));
    }

    #[test]
    fn a_name_counts_only_beside_what_made_it() {
        let temp = Temp::new();
        temp.file("tools/a/Cargo.toml", "");
        temp.file("tools/a/target/debug/a.exe", "12345");
        temp.file("tools/a/target/debug/target/x", "1");
        temp.file("games/b/src/target/enemy.luau", "");
        temp.file("games/b/Target/x", "");
        temp.file("apps/c/node_modules/x/index.js", "");
        temp.file("_toolchains/node/package.json", "");
        temp.file("_toolchains/node/node_modules/npm/index.js", "");
        temp.file("ideas/_dump/old.md", "123");
        temp.file("ideas/Thumbs.db", "1");
        temp.file("tools/_dump/.workstation", "{}");
        let items = find(&temp.0, &rules(&Cleanup::default()));
        assert_eq!(paths(&items), ["ideas/Thumbs.db", "ideas/_dump/", "tools/a/target/"]);
        assert_eq!(
            (items[0].path.as_str(), items[0].bytes),
            ("tools/a/target/", 6),
            "the largest first, with its insides"
        );
    }

    #[test]
    fn the_progress_ends_at_all_of_it() {
        let temp = Temp::new();
        for path in ["tools/a/deep/er/x", "tools/a/_dump/y", "tools/b/z", "ideas/c/d/e"] {
            temp.file(path, "");
        }
        temp.dir("empty");
        let told = Mutex::new(Vec::new());
        super::find(&temp.0, &rules(&Cleanup::default()), &|done| told.lock().unwrap().push(done));
        let told = told.into_inner().unwrap();
        assert!(told.len() > 1 && told.iter().all(|done| (0.0..=1.0).contains(done)), "{told:?}");
        assert!(told.contains(&1.0), "{told:?}");
    }

    #[test]
    fn a_marked_cache_and_a_cargo_build_count_whatever_their_name_but_nothing_in_a_python_environment() {
        let temp = Temp::new();
        let tag = String::from_utf8_lossy(TAG.1);
        temp.file("_cache/cargo/CACHEDIR.TAG", &format!("{tag}\n# made by cargo"));
        temp.file("tools/a/env/CACHEDIR.TAG", &tag);
        temp.file("tools/a/env/pyvenv.cfg", "");
        temp.file("tools/a/env/Lib/__pycache__/x.pyc", "");
        temp.file("games/b/_build/.rustc_info.json", "{}");
        temp.file("tools/b/other/CACHEDIR.TAG", "something else");
        assert_eq!(paths(&find(&temp.0, &rules(&Cleanup::default()))), ["_cache/cargo/", "games/b/_build/"]);
    }

    #[test]
    fn what_git_tracks_is_never_listed_and_built_programs_only_where_ignored() {
        let temp = Temp::new();
        let repo = temp.dir("tools/a");
        temp.file("tools/a/package.json", "{}");
        temp.file("tools/a/.gitignore", "dist\n_dump\n");
        temp.file("tools/a/coverage/kept.html", "");
        temp.file("tools/a/dist/a.js", "");
        temp.file("tools/a/build/icon.ico", "");
        temp.file("tools/a/_dump/repo/.git/HEAD", "");
        temp.file("tools/b/package.json", "{}");
        temp.file("tools/b/dist/b.js", "");
        git(&repo, &["init", "-q"]);
        git(&repo, &["add", "package.json", ".gitignore", "coverage"]);
        let on = Cleanup { switched: [("built".to_string(), true)].into(), ..Cleanup::default() };
        let items = find(&temp.0, &rules(&on));
        assert_eq!(paths(&items), ["tools/a/_dump/", "tools/a/dist/"]);
        assert_eq!(items.iter().find(|i| i.path.ends_with("_dump/")).unwrap().warning, Some(Warning::Repo));
    }

    #[test]
    fn a_worktree_says_what_only_it_holds() {
        let temp = Temp::new();
        let repo = temp.dir("tools/a");
        temp.file("tools/a/a.txt", "a");
        git(&repo, &["init", "-q"]);
        git(&repo, &["add", "."]);
        git(&repo, &["commit", "-qm", "first"]);
        for name in ["clean", "edited", "held", "loose"] {
            git(&repo, &["worktree", "add", "-q", "-b", name, &format!("trees/{name}")]);
        }
        temp.file("tools/a/trees/edited/new.txt", "");
        git(&repo, &["worktree", "lock", "trees/held"]);
        let loose = temp.dir("tools/a/trees/loose");
        git(&loose, &["checkout", "-q", "--detach"]);
        git(&loose, &["commit", "-q", "--allow-empty", "-m", "second"]);
        let items = find(&temp.0, &rules(&Cleanup::default()));
        let warning =
            |name: &str| items.iter().find(|i| i.path == format!("tools/a/trees/{name}/")).unwrap().warning.clone();
        assert_eq!(items.len(), 4, "the repo itself isn't one");
        assert_eq!(warning("clean"), None);
        assert_eq!(warning("edited"), Some(Warning::Uncommitted(1)));
        assert_eq!(warning("held"), Some(Warning::Locked));
        assert_eq!(warning("loose"), Some(Warning::Loose(1)));

        let clean = items.iter().find(|i| i.path.ends_with("clean/")).unwrap();
        assert!(!changed(&temp.0.join(&clean.path), clean));
        temp.file("tools/a/trees/clean/late.txt", "");
        assert!(changed(&temp.0.join(&clean.path), clean), "work that came after the search");
    }

    #[test]
    fn the_users_own_names_are_found_too() {
        let temp = Temp::new();
        temp.file("games/a/old.bak", "12");
        temp.file("games/a/cache/x", "1");
        temp.file("games/b/game.json", "");
        temp.file("games/b/cache/x", "1");
        let own = [("*.bak", ""), ("cache", "game.json")];
        let own = own.map(|(name, beside)| Own { name: name.into(), beside: beside.into() }).to_vec();
        let items = find(&temp.0, &rules(&Cleanup { own, ..Cleanup::default() }));
        assert_eq!(paths(&items), ["games/a/old.bak", "games/b/cache/"]);
    }
}
