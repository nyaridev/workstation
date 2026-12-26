//! Fake: the window on made-up data, for pictures (`--scene`) and tests. Nothing here reads or writes the disk.

// ── Imports ───────────────────────────────
use std::path::PathBuf;

use workstation_core::settings::{Settings, Theme};
use workstation_core::workstations::{Entry, Listing};

use crate::app::{App, Frame, Jobs, Scene};
use crate::update::Step;

// ── Constants ─────────────────────────────
pub const SCENES: &[Scene] = &[
    ("home", |s| *s = app()),
    ("dark", |s| *s = dark(app())),
    ("empty", |s| *s = empty()),
    ("empty-dark", |s| *s = dark(empty())),
    ("loading", |s| s.workstations.listing = None),
    ("native", |s| *s = App { frame: Frame::Native, ..app() }),
    ("mac", |s| *s = App { frame: Frame::Overlay, ..app() }),
    ("setup", |s| {
        *s = app();
        s.workstations.pending_setup = Some("C:/path/to/new".into());
    }),
    ("not-a-workstation", |s| {
        *s = app();
        let root = "C:/path/to/games";
        s.workstations.error = Some(format!("{root} isn't a workstation: it has no .workstation file."));
        s.workstations.offer_setup = Some(root.into());
    }),
    ("notice", |s| {
        *s = app();
        s.workstations.notice = Some("Set up C:/path/to/new: 108 files written.".into());
    }),
    ("update", |s| *s = updating(None, None)),
    ("update-downloading", |s| *s = updating(Some(Step::Downloading(Some(0.4))), None)),
    ("update-error", |s| *s = updating(None, Some("Couldn't check for updates: GitHub didn't answer."))),
];

// ── Private helpers ───────────────────────
fn dark(mut s: App) -> App {
    s.settings.look.theme = Theme::Dark;
    s
}

fn entry(name: &str, root: &str, available: bool) -> Entry {
    Entry { name: name.into(), root: PathBuf::from(root), available }
}

fn updating(step: Option<Step>, error: Option<&str>) -> App {
    let mut s = app();
    s.update.can_update = true;
    s.update.latest = Some("2.1.0".into());
    s.update.step = step;
    s.update.error = error.map(String::from);
    s
}

// ── Public API ────────────────────────────
/// The window with a small made-up workstation open.
pub fn app() -> App {
    let mut settings = Settings::default();
    settings.look.theme = Theme::Light;
    let mut s = App::new(Jobs::default(), settings, Frame::Custom);
    s.update.current = "2.0.0".into();
    s.workstations.listing = Some(Listing {
        workstations: vec![entry("WORKSTATION", "C:/path/to/WORKSTATION", true), entry("work", "D:/work", false)],
        open: Some("C:/path/to/WORKSTATION".into()),
    });
    s
}

/// The window before any workstation is added.
pub fn empty() -> App {
    let mut s = app();
    s.workstations.listing = Some(Listing::default());
    s
}
