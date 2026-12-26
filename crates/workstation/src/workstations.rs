//! Workstations: the workstation list, the last error or notice, and the actions that change them. The header's notices,
//! the first-run screen and Settings all use them.

// ── Imports ───────────────────────────────
use std::path::{Path, PathBuf};

use iro_ui::rune::{FileDialogOptions, FileDialogResult, Tx};
use workstation_core::kit::{self, Setup};
use workstation_core::workstations::{self, Entry, Listing, NOT_A_WORKSTATION};

use crate::app::App;
use crate::projects;

// ── State ─────────────────────────────────
#[derive(Default)]
pub struct State {
    /// `None` until the list is read.
    pub listing: Option<Listing>,
    pub error: Option<String>,
    pub notice: Option<String>,
    /// A folder the user tried to add that isn't a workstation yet, so the window can offer to set it up.
    pub offer_setup: Option<PathBuf>,
    /// A folder waiting for the user's yes before the kit is written into it.
    pub pending_setup: Option<PathBuf>,
    /// The kit is being written.
    pub setting_up: bool,
}

impl State {
    /// The open workstation, or the first when none is.
    pub fn current(&self) -> Option<&Entry> {
        let listing = self.listing.as_ref()?;
        let open = listing.workstations.iter().find(|w| Some(&w.root) == listing.open.as_ref());
        open.or(listing.workstations.first())
    }
}

// ── Private helpers ───────────────────────
// Runs `work`, which changes the list, and shows its answer. `added` is a folder being added: when it isn't a
// workstation, the notice offers to set it up.
fn run(s: &mut App, added: Option<PathBuf>, work: impl FnOnce(&Path) -> Result<Listing, String> + Send + 'static) {
    s.workstations.notice = None;
    s.workstations.offer_setup = None;
    s.jobs.run("workstations", move |config| work(&config), move |s, answer, _| answered(s, answer, added));
}

fn answered(s: &mut App, answer: Result<Listing, String>, added: Option<PathBuf>) {
    match answer {
        Ok(listing) => {
            s.workstations.listing = Some(listing);
            s.workstations.error = None;
            projects::follow(s);
        }
        Err(error) => {
            s.workstations.offer_setup = added.filter(|_| error.contains(NOT_A_WORKSTATION));
            s.workstations.error = Some(error);
        }
    }
}

// Asks for a folder in the system's dialog; `then` gets the one picked.
fn pick(tx: &mut Tx, then: fn(&mut App, PathBuf)) {
    let options = FileDialogOptions { title: "Pick a workstation folder".into(), ..FileDialogOptions::new() };
    tx.open_folder(options, move |s: &mut App, answer: FileDialogResult, _| match answer {
        Ok(Some(folder)) => then(s, folder),
        Ok(None) => {}
        Err(error) => s.workstations.error = Some(error.to_string()),
    });
}

fn setup_notice(root: &Path, written: usize, skipped: usize) -> String {
    let kept = if skipped > 0 { format!(", {skipped} already there and kept") } else { String::new() };
    format!("Set up {}: {written} files written{kept}.", root.display())
}

// ── Public API ────────────────────────────
/// Reads the saved list.
pub fn load(s: &mut App) {
    run(s, None, workstations::list);
}

/// Lets the user pick a workstation to add.
pub fn add(tx: &mut Tx) {
    pick(tx, |s, root| {
        let folder = root.clone();
        run(s, Some(root), move |config| workstations::add(config, &folder));
    });
}

/// Lets the user pick where to set up a starter workstation; [`confirm_setup`] writes it.
pub fn set_up(tx: &mut Tx) {
    pick(tx, |s, root| s.workstations.pending_setup = Some(root));
}

/// Sets up the picked folder, after the user said yes; it writes files.
pub fn confirm_setup(s: &mut App) {
    let Some(root) = s.workstations.pending_setup.clone().filter(|_| !s.workstations.setting_up) else { return };
    s.workstations.setting_up = true;
    s.workstations.notice = None;
    s.workstations.offer_setup = None;
    let folder = root.clone();
    let work = move |config: PathBuf| {
        let done = kit::setup(&folder)?;
        Ok((workstations::add(&config, &folder)?, done))
    };
    s.jobs.run("set up", work, move |s, answer: Result<(Listing, Setup), String>, _| {
        s.workstations.setting_up = false;
        s.workstations.pending_setup = None;
        let notice = answer.as_ref().ok().map(|(_, done)| setup_notice(&root, done.written.len(), done.skipped.len()));
        answered(s, answer.map(|(listing, _)| listing), None);
        s.workstations.notice = notice;
    });
}

/// Opens a saved workstation.
pub fn open(s: &mut App, root: PathBuf) {
    run(s, None, move |config| workstations::open(config, &root));
}

/// Takes a workstation off the list; its folder stays as it is.
pub fn remove(s: &mut App, root: PathBuf) {
    run(s, None, move |config| workstations::remove(config, &root));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_notice_says_what_was_written_and_kept() {
        let root = Path::new("work");
        assert_eq!(setup_notice(root, 108, 0), "Set up work: 108 files written.");
        assert_eq!(setup_notice(root, 100, 8), "Set up work: 100 files written, 8 already there and kept.");
    }
}
