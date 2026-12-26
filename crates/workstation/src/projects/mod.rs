//! Projects: the open workstation's project list. This file holds what the list knows and how it's read; the rest of the
//! folder draws it.

pub mod badges;
mod fields;
pub mod filter;
mod filters;
mod fold;
mod line;
mod list;
mod pan;
pub mod register;
mod row;
pub mod tag_dialog;
mod tag_sections;

// ── Imports ───────────────────────────────
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use iro_ui::headless::ComboboxState;
use iro_ui::rune::{El, TextEdit, Tx};
use iro_ui::style::Look;
use workstation_core::scan::{self, Project, Scan};
use workstation_core::watch::{self, Watch};
use workstation_core::{git, paths, settings};

use crate::app::App;
use filter::{Filters, Inside, SortBy, Statuses};
pub use fold::Fold;
pub use list::view;
use tag_sections::TagCount;

// ── State ─────────────────────────────────
#[derive(Default)]
pub struct State {
    /// The workstation listed; `None` while there's none, or it isn't there.
    root: Option<PathBuf>,
    /// `None` while the first scan runs.
    pub scan: Option<Scan>,
    /// Counts scans, so a slow one that ends late doesn't replace a newer one.
    scans: u64,
    /// The scan's projects that aren't inside another, and by path the ones that are.
    top: Vec<Project>,
    inside: Inside,
    /// Every tag in use, most used first.
    tags: Vec<TagCount>,
    pub git: Statuses,
    /// Unix seconds by path; read only while the list is sorted by it.
    pub edited: HashMap<String, u64>,
    pub filters: Filters,
    search: TextEdit,
    /// Why the last folder didn't open.
    open_error: Option<String>,
    /// The projects showing what's inside them, by path, and those opening or closing.
    pub expanded: HashSet<String>,
    folds: HashMap<String, Fold>,
    /// A project to open or close at the next poll: its menu has no clock to start the ink with.
    toggle: Option<(String, fold::Times)>,
    /// The hovered row's name, sliding when it's too long.
    pan: Option<pan::Pan>,
    /// The repos being pulled, by path.
    pulling: HashSet<String>,
    /// The row whose right-click menu is open, and where.
    pub menu: Option<(String, (f32, f32))>,
    pub filters_open: bool,
    /// The Filters menu's tag, status, owner and stack pickers.
    pickers: [ComboboxState; 4],
    pub tag_dialog: Option<tag_dialog::State>,
    pub register: Option<register::State>,
    /// Reports changes on disk while it's kept.
    watch: Option<Watch>,
}

impl State {
    /// Shows a scan.
    pub fn show(&mut self, scan: Scan) {
        (self.top, self.inside) = filter::nest(&scan.projects);
        self.tags = filter::tag_counts(&scan.projects);
        self.scan = Some(scan);
    }

    fn projects(&self) -> &[Project] {
        self.scan.as_ref().map_or(&[], |scan| &scan.projects)
    }

    /// The filters with what's typed in the search.
    fn active(&self) -> Filters {
        Filters { query: self.search.text.clone(), ..self.filters.clone() }
    }

    pub fn find(&self, path: &str) -> Option<&Project> {
        self.projects().iter().find(|p| p.path == path)
    }
}

// ── Private helpers ───────────────────────
fn read_git(s: &mut App) {
    let Some(root) = s.projects.root.clone() else { return };
    // Repo folders inside homes (a game home's `game/`) get badges too.
    let folders = s.projects.projects().iter().flat_map(|p| p.folders.iter().filter(|f| f.repo).map(|f| &f.path));
    let paths: Vec<String> = s.projects.projects().iter().map(|p| &p.path).chain(folders).cloned().collect();
    let asked = root.clone();
    let work = move |_| {
        // A folder gone since the scan is left out; the next scan drops it.
        let found = paths.into_iter().filter_map(|path| Some((path.clone(), paths::folder_of(&root, &path).ok()?)));
        git::statuses(found.collect())
    };
    s.jobs.run("git status", work, move |s, statuses, _| {
        if s.projects.root == Some(asked) {
            s.projects.git = statuses;
        }
    });
}

fn read_edited(s: &mut App) {
    if s.projects.filters.sort != SortBy::Edited {
        return;
    }
    let Some(root) = s.projects.root.clone() else { return };
    let paths: Vec<String> = s.projects.top.iter().map(|p| p.path.clone()).collect();
    let asked = root.clone();
    s.jobs.run(
        "last edited",
        move |_| scan::last_edited(&root, &paths),
        move |s, edited, _| {
            if s.projects.root == Some(asked) {
                s.projects.edited = edited;
            }
        },
    );
}

// Reports changes on disk from now on. A watcher that can't start only stops live updates.
fn start_watch(s: &mut App) {
    let Some(root) = s.projects.root.clone() else { return };
    let changed = s.jobs.reporter(|s, _| reload(s));
    let asked = root.clone();
    s.jobs.run(
        "watch",
        move |_| watch::watch(&root, changed),
        move |s, watch, _| {
            if s.projects.root == Some(asked) {
                s.projects.watch = watch.ok();
            }
        },
    );
}

// ── Public API ────────────────────────────
/// Lists the open workstation, after the list of workstations was read or changed.
pub fn follow(s: &mut App) {
    let root = s.workstations.current().filter(|w| w.available).map(|w| w.root.clone());
    if s.projects.root == root {
        return;
    }
    let saved = root.as_ref().and_then(|root| s.settings.filters.get(&*root.to_string_lossy()));
    let filters = Filters::restore(saved);
    s.projects = State { root, filters, ..State::default() };
    start_watch(s);
    reload(s);
}

/// Scans again; the current list stays on screen until the new one arrives, so filters and scrolling stay put.
pub fn reload(s: &mut App) {
    let Some(root) = s.projects.root.clone() else { return };
    s.projects.scans += 1;
    let (asked, number) = (root.clone(), s.projects.scans);
    s.jobs.run(
        "scan",
        move |_| scan::scan(&root),
        move |s, scan, _| {
            if s.projects.root == Some(asked) && s.projects.scans == number {
                s.projects.show(scan);
                read_git(s);
                read_edited(s);
            }
        },
    );
}

/// Reads what changes without the watcher seeing it, once the window is in front again: commits happen inside `.git`,
/// which it leaves out, and edits don't change the list.
pub fn refresh(s: &mut App) {
    read_git(s);
    read_edited(s);
}

/// What the list opens over the window.
pub fn dialogs(s: &App, look: &Look, layer: &mut Vec<El>) {
    tag_dialog::view(s, look, layer);
}

/// Moves what opens and closes on; says whether the list changed.
pub fn poll(s: &mut App, now: f64, tx: &mut Tx) -> bool {
    let toggled = s.projects.toggle.take();
    if let Some((path, times)) = &toggled {
        fold::toggle(&mut s.projects, path, *times, tx);
    }
    pan::poll(&mut s.projects, now, tx);
    fold::poll(&mut s.projects, now, tx) | toggled.is_some()
}

/// Changes the filters and saves all but the search for the next start.
fn set_filters(s: &mut App, change: impl FnOnce(&mut Filters)) {
    let before = s.projects.filters.clone();
    change(&mut s.projects.filters);
    let kept = s.projects.filters.save();
    if s.projects.filters.sort != before.sort {
        read_edited(s);
    }
    let Some(root) = s.projects.root.clone().filter(|_| kept != before.save()) else { return };
    s.settings.filters.insert(root.to_string_lossy().into_owned(), kept.clone());
    // One that can't be saved only costs the filters at the next start.
    s.jobs.run(
        "save filters",
        move |config| settings::set_filters(&config, &root.to_string_lossy(), kept),
        |_, _, _| {},
    );
}

/// Clears every filter and the search.
fn clear_filters(s: &mut App) {
    s.projects.search = TextEdit::new("");
    set_filters(s, |filters| *filters = filters.cleared());
}

/// Opens a project's folder in the system's file manager.
pub fn open_folder(s: &mut App, path: String) {
    let Some(root) = s.projects.root.clone() else { return };
    s.jobs.run(
        "open folder",
        move |_| paths::folder_of(&root, &path),
        |s, folder, tx| {
            let opened = folder.and_then(|folder| tx.open_path(folder).map_err(|e| e.to_string()));
            s.projects.open_error = opened.err();
        },
    );
}

/// Opens a repo's remote page in the browser.
pub fn open_page(s: &mut App, path: String) {
    let Some(root) = s.projects.root.clone() else { return };
    let work = move |_| {
        let repo = repo_at(&root, &path)?;
        git::web_url(&repo).ok_or_else(|| "This repo has no remote with a web page.".to_string())
    };
    s.jobs.run("open page", work, |s, page, tx| {
        if let Err(error) = page.and_then(|page| tx.open_url(&page).map_err(|e| e.to_string())) {
            s.fail("Couldn't open the repo's page", error, tx);
        }
    });
}

/// Pulls a repo by fast-forward, says how it went, then scans again so its badges catch up.
pub fn pull(s: &mut App, path: String, name: String) {
    let Some(root) = s.projects.root.clone() else { return };
    if !s.projects.pulling.insert(path.clone()) {
        return;
    }
    let repo = path.clone();
    s.jobs.run(
        "pull",
        move |_| git::pull(&repo_at(&root, &repo)?),
        move |s, pulled, tx: &mut Tx| {
            s.projects.pulling.remove(&path);
            match pulled {
                Ok(0) => s.done(format!("{name} is up to date"), tx),
                Ok(1) => s.done(format!("Pulled 1 commit into {name}"), tx),
                Ok(n) => s.done(format!("Pulled {n} commits into {name}"), tx),
                Err(error) => return s.fail(format!("Couldn't pull {name}"), error, tx),
            }
            reload(s);
        },
    );
}

/// The repo at a project's or folder's path.
pub fn repo_at(root: &std::path::Path, path: &str) -> Result<PathBuf, String> {
    git::repo_dir(&paths::folder_of(root, path)?).ok_or_else(|| "This folder isn't a git repo.".to_string())
}

/// The workstation the list shows.
pub fn root(s: &App) -> Option<PathBuf> {
    s.projects.root.clone()
}

#[cfg(test)]
mod tests;
