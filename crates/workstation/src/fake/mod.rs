//! Fake: the window on made-up data, for pictures (`--scene`) and tests. Nothing here reads or writes the disk.

mod made_up;

// ── Imports ───────────────────────────────
use std::path::PathBuf;

use workstation_core::scan::Scan;
use workstation_core::settings::{Settings, Theme};
use workstation_core::workstations::{Entry, Listing};

use crate::app::{App, Frame, Jobs, Scene, View};
use crate::update::Step;
use crate::{history, milestones, projects, settings, when};
pub use made_up::{projects, statuses};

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
    ("unavailable", |s| {
        *s = app();
        let listing = s.workstations.listing.as_mut().expect("a listing");
        listing.open = Some("D:/work".into());
    }),
    ("scanning", |s| {
        *s = app();
        s.projects = projects::State::default();
    }),
    ("open", |s| *s = opened()),
    ("open-dark", |s| *s = dark(opened())),
    ("broken", |s| {
        *s = app();
        let error = "games/godot/swamp/.workstation can't be read: expected `,` or `}` at line 3 column 5";
        s.projects.scan.as_mut().expect("a scan").errors.push(error.into());
    }),
    ("filters", |s| {
        *s = app();
        s.projects.filters_open = true;
    }),
    ("filtered", |s| {
        *s = app();
        let filters = &mut s.projects.filters;
        (filters.status, filters.tags, filters.planned) = ("in-development".into(), vec!["godot".into()], true);
    }),
    ("nothing-matches", |s| {
        *s = app();
        (s.projects.filters.owner, s.projects.filters.changed) = ("nobody".into(), true);
    }),
    ("menu", |s| {
        *s = app();
        s.projects.menu = Some(("apps/desktop/workstation/".into(), (420.0, 490.0)));
    }),
    ("tags", |s| {
        *s = app();
        projects::tag_dialog::open(s, "games/godot/swamp/");
    }),
    ("history", |s| *s = overview()),
    ("history-dark", |s| *s = dark(overview())),
    ("commits", |s| {
        *s = overview();
        let panel = s.history.as_mut().expect("the panel");
        panel.overview.as_mut().expect("an overview").changes.truncate(2);
        panel.open.clear();
    }),
    ("milestones", |s| {
        *s = app();
        milestones::open(s, "games/godot/swamp/".into(), Some("Server".into()));
    }),
    ("settings", |s| *s = in_settings(settings::Page::Workstations)),
    ("settings-app", |s| *s = in_settings(settings::Page::App)),
    ("settings-dark", |s| *s = dark(in_settings(settings::Page::App))),
    ("removing", |s| {
        *s = in_settings(settings::Page::Workstations);
        s.settings_page.removing = Some("D:/work".into());
    }),
    ("register", |s| {
        *s = app();
        projects::register::open(s, "tools/rename/");
    }),
];

// ── Private helpers ───────────────────────
fn dark(mut s: App) -> App {
    s.settings.look.theme = Theme::Dark;
    s
}

// The app's own git overview, its first file open.
pub fn overview() -> App {
    let mut s = app();
    let mut panel = history::State::new("apps/desktop/workstation/".into(), "Workstation".into());
    (panel.overview, panel.diffs, panel.commits) = made_up::overview();
    panel.open = vec!["src/app/App.tsx".into()];
    s.history = Some(panel);
    s
}

fn in_settings(page: settings::Page) -> App {
    let mut s = app();
    s.view = View::Settings;
    s.settings_page.page = page;
    let update = &mut s.update;
    (update.can_update, update.checked_at) = (true, Some(when::now() as u64 - 600));
    s
}

// A home and a suite showing what's inside them.
fn opened() -> App {
    let mut s = app();
    s.projects.expanded = ["games/godot/swamp/", "frameworks/kit/"].map(String::from).into();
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
    s.projects.show(Scan { projects: projects(), errors: Vec::new() });
    s.projects.git = statuses();
    s
}

/// The window before any workstation is added.
pub fn empty() -> App {
    let mut s = app();
    s.workstations.listing = Some(Listing::default());
    s
}
