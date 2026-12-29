//! Cleanup: the page that lists what can be removed from the open workstation, by the user's list of names, and moves what
//! they tick to the Recycle Bin. Nothing is ticked for them, and nothing goes without a yes.

mod items;
mod list;
mod page;

// ── Imports ───────────────────────────────
use std::collections::HashSet;
use std::path::PathBuf;

use iro_ui::rune::{El, TextEdit, Tx};
use iro_ui::style::Look;
use iro_ui::{Variant, format_bytes};
use workstation_core::cleanup::{self, Item};
use workstation_core::settings::Cleanup;

use crate::app::{App, View};
use crate::shell::Confirm;
use crate::{preferences, sizes, when};

pub use page::view;

// ── Constants ─────────────────────────────
/// What the system calls it.
pub const BIN: &str = if cfg!(windows) { "Recycle Bin" } else { "Trash" };

// ── State ─────────────────────────────────
#[derive(Default)]
pub struct State {
    /// What the last search found in `root`, the largest first; `None` before the first one.
    found: Option<Vec<Item>>,
    root: Option<PathBuf>,
    /// When, in Unix seconds.
    at: i64,
    /// How much of the search that's running is done, from 0 to 1.
    searching: Option<f32>,
    /// The list changed during a search, so another one follows.
    again: bool,
    /// What the finds are searched for.
    query: TextEdit,
    /// The paths ticked.
    picked: HashSet<String>,
    /// The rules that show all they found, not only the largest.
    whole: HashSet<String>,
    /// The question before anything goes, and whether it's being done.
    asking: bool,
    removing: bool,
    /// The panel with the list is open.
    pub editing: bool,
    name: TextEdit,
    beside: TextEdit,
    /// The name that can't be added, and why.
    refused: Option<(String, String)>,
}

impl State {
    pub fn show(&mut self, root: PathBuf, found: Vec<Item>) {
        self.picked.retain(|path| found.iter().any(|item| item.path == *path));
        (self.found, self.root, self.at) = (Some(found), Some(root), when::now());
    }

    /// Why what's typed can't be added; nothing once it's changed.
    fn refusal(&self) -> Option<&str> {
        self.refused.as_ref().filter(|(name, _)| *name == self.name.text).map(|(_, why)| why.as_str())
    }

    fn items(&self) -> &[Item] {
        self.found.as_deref().unwrap_or_default()
    }

    /// Asks whether what's ticked may go.
    pub fn ask(&mut self) {
        self.asking = true;
    }

    /// Shows a search that's this far, for a scene.
    pub fn searched(&mut self, done: f32) {
        self.searching = Some(done);
    }

    /// Searches the finds, for a scene.
    pub fn look_for(&mut self, query: &str) {
        self.query = TextEdit::new(query);
    }

    fn ticked(&self) -> impl Iterator<Item = &Item> {
        self.items().iter().filter(|item| self.picked.contains(&item.path))
    }

    /// Ticks these, or unticks them when all of them are.
    pub fn tick(&mut self, paths: Vec<String>) {
        if paths.iter().all(|path| self.picked.contains(path)) {
            self.picked.retain(|path| !paths.contains(path));
        } else {
            self.picked.extend(paths);
        }
    }
}

/// One item, and why it stays when it couldn't go.
type Removed = (Result<(), String>, Item);

// ── Private helpers ───────────────────────
fn open_root(s: &App) -> Option<PathBuf> {
    s.workstations.current().filter(|w| w.available).map(|w| w.root.clone())
}

/// Searches the open workstation; what was found before stays on screen meanwhile.
fn search(s: &mut App) {
    let Some(root) = open_root(s) else { return };
    if s.cleanup.searching.is_some() {
        s.cleanup.again = true;
        return;
    }
    s.cleanup.searching = Some(0.0);
    let window = s.jobs.window();
    let rules = cleanup::rules(&s.settings.cleanup);
    let work = move |_| {
        let tell = |done: f32| {
            let Some(window) = &window else { return };
            window.update(move |s, tx| {
                // Told by many threads, so not always in order.
                s.cleanup.searching = s.cleanup.searching.map(|before| before.max(done));
                tx.animated();
            });
        };
        let found = cleanup::find(&root, &rules, &tell);
        Ok((root, found))
    };
    s.jobs.run("cleanup", work, searched);
}

/// Shows what a search found, then searches once more if something changed meanwhile.
fn searched(s: &mut App, answer: Result<(PathBuf, Vec<Item>), String>, tx: &mut Tx) {
    s.cleanup.searching = None;
    match answer {
        Ok((root, found)) if open_root(s).as_ref() == Some(&root) => s.cleanup.show(root, found),
        Ok(_) => s.cleanup.again = true,
        Err(error) => s.fail("Couldn't search the workstation", error, tx),
    }
    if std::mem::take(&mut s.cleanup.again) {
        search(s);
    }
    // Rune shows at once what no click asked for, unless told to move.
    tx.animated();
}

/// Saves a changed list and searches by it.
fn change(s: &mut App, change: impl FnOnce(&mut Cleanup)) {
    let mut list = s.settings.cleanup.clone();
    change(&mut list);
    preferences::set_cleanup(s, list);
    search(s);
}

/// Moves what's ticked to the bin, one after the other: one that can't go doesn't hold up the rest.
fn remove(s: &mut App) {
    let Some(root) = s.cleanup.root.clone() else { return };
    let items: Vec<Item> = s.cleanup.ticked().cloned().collect();
    s.cleanup.removing = true;
    let work = move |_| Ok(items.into_iter().map(|item| (cleanup::remove(&root, &item), item)).collect());
    s.jobs.run("remove", work, removed);
}

/// Says how it went and leaves out what's gone.
fn removed(s: &mut App, done: Result<Vec<Removed>, String>, tx: &mut Tx) {
    (s.cleanup.removing, s.cleanup.asking) = (false, false);
    s.cleanup.picked.clear();
    tx.animated();
    let done = match done {
        Ok(done) => done,
        Err(error) => {
            s.fail(format!("Couldn't move everything to the {BIN}"), error, tx);
            // Some of it may be gone.
            return search(s);
        }
    };
    let (gone, left): (Vec<_>, Vec<_>) = done.into_iter().partition(|(done, _)| done.is_ok());
    let paths: HashSet<&str> = gone.iter().map(|(_, item)| item.path.as_str()).collect();
    if let Some(found) = &mut s.cleanup.found {
        found.retain(|item| !paths.contains(item.path.as_str()));
    }
    if !gone.is_empty() {
        let bytes = gone.iter().map(|(_, item)| item.bytes).sum();
        s.done(format!("Moved {} to the {BIN}", format_bytes(bytes)), tx);
        sizes::again(s);
    }
    if let Some(why) = left.iter().find_map(|(done, _)| done.as_ref().err()) {
        let count = left.len();
        let what = if count == 1 { "1 item stays".into() } else { format!("{count} items stay") };
        s.fail(format!("{what} where it was"), why.clone(), tx);
    }
}

// ── Public API ────────────────────────────
/// Goes to the page, and searches unless this workstation has been.
pub fn open(s: &mut App) {
    s.view = View::Cleanup;
    if s.cleanup.root != open_root(s) {
        (s.cleanup.found, s.cleanup.picked) = (None, HashSet::new());
        search(s);
    }
}

/// What opens over the page: the question before anything goes, and the list.
pub fn dialogs(s: &App, look: &Look, layer: &mut Vec<El>) {
    list::view(s, look, layer);
    if !s.cleanup.asking {
        return;
    }
    let (mut count, mut bytes, mut risky) = (0, 0, 0);
    for item in s.cleanup.ticked() {
        (count, bytes, risky) = (count + 1, bytes + item.bytes, risky + usize::from(item.warning.is_some()));
    }
    let what = if count == 1 { "1 item".into() } else { format!("{count} items") };
    let mut words = format!(
        "They take {}. You can put them back from there, and the space is free once you empty it.",
        format_bytes(bytes)
    );
    if cfg!(windows) {
        words += " A full Recycle Bin drops its oldest items for good.";
    }
    match risky {
        0 => {}
        1 => words += " 1 of them may hold work that isn't saved anywhere else.",
        n => words += &format!(" {n} of them may hold work that isn't saved anywhere else."),
    }
    let question = Confirm {
        key: "cleanup",
        title: format!("Move {what} to the {BIN}?"),
        description: words,
        confirm: "Move",
        variant: Variant::Danger,
        busy: s.cleanup.removing,
    };
    let cancel = |s: &mut App| s.cleanup.asking = false;
    question.build(look, layer, cancel, |s: &mut App, _: &mut Tx| remove(s));
}

#[cfg(test)]
mod tests;
