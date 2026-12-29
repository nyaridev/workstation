//! Projects: the open workstation's project list. This file holds what the list knows and how it's read; the rest of the
//! folder draws it.

pub mod badges;
mod fields;
pub mod filter;
mod filters;
mod line;
mod list;
mod pan;
pub mod pins;
pub mod problems;
mod reads;
pub mod register;
mod row;
pub mod tag_dialog;
mod tag_sections;

// ── Imports ───────────────────────────────
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use iro_ui::headless::ComboboxState;
use iro_ui::rune::{El, TextEdit, Tx};
use iro_ui::style::Look;
use workstation_core::scan::{self, Project, Scan};
use workstation_core::watch::{self, Watch};
use workstation_core::{git, paths, settings};

use crate::app::{App, View};
use crate::{history, preferences, sizes};
use filter::{Filters, Inside, SortBy, Statuses};
pub use line::{Spread, between};
pub use list::view;
use tag_sections::TagCount;

// ── Constants ─────────────────────────────
/// How many rows grow into the list at once, about what the window shows. The rest show as they are: one without a height
/// takes no room, so each more has the list build a row more in that same frame.
const ENTER: usize = 12;

// ── State ─────────────────────────────────
#[derive(Default)]
pub struct State {
    /// The workstation listed; `None` while there's none, or it isn't there.
    root: Option<PathBuf>,
    /// `None` while the first scan runs.
    pub scan: Option<Scan>,
    /// Counts scans, so a slow one that ends late doesn't replace a newer one.
    scans: u64,
    /// The scan's projects that aren't inside another, by name, and by path the ones that are.
    top: Vec<Arc<Project>>,
    inside: Inside,
    /// Every tag in use, most used first.
    tags: Vec<TagCount>,
    pub git: Statuses,
    reads: reads::Reads,
    /// Unix seconds by path; read only while the list is sorted by it.
    pub edited: HashMap<String, u64>,
    /// It's being read, and asked for again meanwhile: every file is looked at, so one read runs at a time.
    reading_edited: bool,
    edited_again: bool,
    pub filters: Filters,
    search: TextEdit,
    search_edge: filters::SearchEdge,
    /// What the list is searched for: what's typed, a frame later. Rune lands at once all that changes with a key.
    searched: String,
    /// When something was typed that the list isn't searched for yet.
    typed: Option<f64>,
    /// The project whose config problems show, by path.
    pub problems_of: Option<String>,
    /// Why the last folder didn't open.
    open_error: Option<String>,
    /// The projects showing what's inside them, by path.
    pub expanded: HashSet<String>,
    /// Rows glide to their places: after a filter or a pin, and not while one unfolds, which moves the others itself.
    glides: bool,
    /// What a filter or a pin just brought into the list, drawn once without a height so it can grow.
    entering: HashSet<String>,
    /// It's been drawn like that.
    entered: bool,
    /// The hovered row's name, sliding when it's too long.
    pan: Option<pan::Pan>,
    /// Names rolling back to their start, their rows no longer hovered.
    leaving: Vec<pan::Pan>,
    /// The repos being pulled, by path.
    pulling: HashSet<String>,
    /// The row whose right-click menu is open, and where.
    pub menu: Option<(String, (f32, f32))>,
    pub filters_open: bool,
    /// The Filters menu's tag, status, owner and stack pickers.
    pickers: [ComboboxState; 4],
    pub tag_dialog: Option<tag_dialog::State>,
    pub register: Option<register::State>,
    /// A project to show once it's been read, picked in the taskbar's menu.
    asked: Option<String>,
    /// Reports changes on disk while it's kept.
    watch: Option<Watch>,
}

/// A scan with what the list needs from it. Sorting thousands of projects takes longer than a frame, so the scan's job
/// makes it, not the window.
pub struct Listed {
    scan: Scan,
    top: Vec<Arc<Project>>,
    inside: Inside,
    tags: Vec<TagCount>,
}

impl From<Scan> for Listed {
    fn from(scan: Scan) -> Listed {
        let (top, inside) = filter::nest(&scan.projects);
        Listed { tags: filter::tag_counts(&scan.projects), top, inside, scan }
    }
}

impl State {
    /// Shows a scan.
    pub fn show(&mut self, scan: impl Into<Listed>) {
        let Listed { scan, top, inside, tags } = scan.into();
        (self.top, self.inside, self.tags) = (top, inside, tags);
        self.scan = Some(scan);
    }

    pub fn projects(&self) -> &[Project] {
        self.scan.as_ref().map_or(&[], |scan| &scan.projects)
    }

    /// The filters with the search.
    fn active(&self) -> Filters {
        Filters { query: self.searched.clone(), ..self.filters.clone() }
    }

    pub fn find(&self, path: &str) -> Option<&Project> {
        self.projects().iter().find(|p| p.path == path)
    }
}

// ── Private helpers ───────────────────────
fn read_edited(s: &mut App) {
    if s.projects.filters.sort != SortBy::Edited {
        return;
    }
    if s.projects.reading_edited {
        s.projects.edited_again = true;
        return;
    }
    let Some(root) = s.projects.root.clone() else { return };
    let paths: Vec<String> = s.projects.top.iter().map(|p| p.path.clone()).collect();
    s.projects.reading_edited = true;
    let asked = root.clone();
    s.jobs.run(
        "last edited",
        move |_| Ok(scan::last_edited(&root, &paths)),
        move |s, edited, _| {
            if s.projects.root == Some(asked) {
                show_edited(s, edited);
            }
        },
    );
}

// Shows when each project was edited, then reads it once more if that was asked for meanwhile. What was read before stays
// when the read crashed.
fn show_edited(s: &mut App, edited: Result<HashMap<String, u64>, String>) {
    if let Ok(edited) = edited {
        s.projects.edited = edited;
    }
    s.projects.reading_edited = false;
    if std::mem::take(&mut s.projects.edited_again) {
        read_edited(s);
    }
}

// Shows a scan and reads what goes with it. The list from before stays when the scan crashed; without one it's empty,
// so the window doesn't wait for it.
fn scanned(s: &mut App, scan: Result<Listed, String>, tx: &mut Tx) {
    match scan {
        Ok(scan) => s.projects.show(scan),
        Err(error) => {
            if s.projects.scan.is_none() {
                s.projects.show(Scan { projects: Vec::new() });
            }
            return s.fail("Couldn't read the projects", error, tx);
        }
    }
    pins::show_in_taskbar(s);
    if let Some(path) = s.projects.asked.take() {
        show(s, path, tx);
    }
    reads::all_due(s);
    read_edited(s);
    sizes::read(s);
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
        move |_| Ok(Listed::from(scan::scan(&root))),
        move |s, scan, tx| {
            if s.projects.root == Some(asked) && s.projects.scans == number {
                scanned(s, scan, tx);
            }
        },
    );
}

/// Brings a project into view and opens it, as a click on its row does.
pub fn show(s: &mut App, path: String, tx: &mut Tx) {
    if s.projects.scan.is_none() {
        s.projects.asked = Some(path);
        return;
    }
    let Some(p) = s.projects.find(&path) else { return };
    let (name, repo, finished) = (p.name.clone(), p.repo, filter::is_finished(p));
    let holds = !p.folders.is_empty() || s.projects.inside.contains_key(&path);
    if !s.projects.active().show(p, &s.projects.git, &s.projects.inside) {
        clear_filters(s);
        if finished {
            set_filters(s, |filters| filters.unfinished = false);
        }
    }
    s.view = View::Projects;
    // At once: on a list at rest, this Rune drops a long glide to a row that isn't built yet.
    tx.scroll_center_in_instant("project-list", list::key_of(s, &path));
    if holds {
        s.projects.expanded.insert(path);
    } else if repo {
        history::open(s, path, name);
    }
}

/// Reads what changes without the watcher seeing it, once the window is in front again: commits happen inside `.git`,
/// which it leaves out, and edits don't change the list.
pub fn refresh(s: &mut App) {
    reads::all_due(s);
    read_edited(s);
}

/// What the list opens over the window.
pub fn dialogs(s: &App, look: &Look, layer: &mut Vec<El>) {
    tag_dialog::view(s, look, layer);
    problems::view(s, look, layer);
}

/// Searches for what was typed, and moves new rows and the hovered name on; says whether the list changed.
pub fn poll(s: &mut App, now: f64, tx: &mut Tx) -> bool {
    let mut entered = false;
    if s.projects.search.text != s.projects.searched {
        if now > *s.projects.typed.get_or_insert(now) {
            glide(s, |s| s.projects.searched = s.projects.search.text.clone());
            s.projects.typed = None;
            tx.animated();
            entered = true;
        }
        tx.wake_after(Duration::ZERO);
    }
    let list = &mut s.projects;
    if !list.entering.is_empty() {
        if std::mem::replace(&mut list.entered, true) {
            entered = true;
            list.entering.clear();
            // Rune shows at once what no click asked for, unless told to move.
            tx.animated();
        }
        tx.wake_after(Duration::ZERO);
    }
    pan::poll(list, now, tx) | entered
}

/// Runs `change`, and lets the list's rows glide to where it puts them.
fn glide(s: &mut App, change: impl FnOnce(&mut App)) {
    let before: HashSet<String> = list::keys(s).into_iter().collect();
    change(s);
    let new = list::keys(s).into_iter().filter(|key| !before.contains(key)).take(ENTER).collect();
    let list = &mut s.projects;
    (list.glides, list.entering, list.entered) = (true, new, false);
}

/// Opens the project at `path` to show what's inside, or closes it.
fn toggle(s: &mut App, path: &str) {
    s.projects.glides = false;
    if !s.projects.expanded.remove(path) {
        s.projects.expanded.insert(path.to_string());
    }
}

/// Changes the filters and saves all but the search for the next start.
fn set_filters(s: &mut App, change: impl FnOnce(&mut Filters)) {
    let before = s.projects.filters.clone();
    glide(s, |s| change(&mut s.projects.filters));
    let kept = s.projects.filters.save();
    if s.projects.filters.sort != before.sort {
        read_edited(s);
    }
    if s.projects.filters.changed && !before.changed {
        reads::next(s);
    }
    let Some(root) = s.projects.root.clone().filter(|_| kept != before.save()) else { return };
    s.settings.filters.insert(root.to_string_lossy().into_owned(), kept.clone());
    preferences::save(s, None, move |config| settings::set_filters(config, &root.to_string_lossy(), kept));
}

/// Clears every filter and the search.
fn clear_filters(s: &mut App) {
    s.projects.search = TextEdit::new("");
    set_filters(s, |filters| *filters = filters.cleared());
}

fn open_in(s: &mut App, path: String, inside: &'static str) {
    let Some(root) = s.projects.root.clone() else { return };
    s.jobs.run(
        "open folder",
        move |_| paths::folder_of(&root, &path).map(|folder| folder.join(inside)),
        |s, folder, tx| {
            let opened = folder.and_then(|folder| tx.open_path(folder).map_err(|e| e.to_string()));
            s.projects.open_error = opened.err();
        },
    );
}

/// Opens a project's folder in the system's file manager.
pub fn open_folder(s: &mut App, path: String) {
    open_in(s, path, "");
}

/// Opens a project's `.workstation` in the user's own app for it; the system asks for one the first time.
pub fn open_file(s: &mut App, path: String) {
    open_in(s, path, scan::FILE_NAME);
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
