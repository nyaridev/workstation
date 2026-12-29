//! Fake: the window on made-up data, for pictures (`--scene`) and tests. Nothing here reads or writes the disk.

mod made_up;

// ── Imports ───────────────────────────────
use std::path::PathBuf;
use std::time::Duration;

use iro_ui::rune::Tx;
use workstation_core::scan::{Project, Scan};
use workstation_core::settings::{Own, Settings, Theme};
use workstation_core::sizes::Sizes;
use workstation_core::workstations::{Entry, Listing};

use crate::app::{App, Frame, Jobs, Scene, View};
use crate::projects::filter::SortBy;
use crate::shell::curtain;
use crate::update::Step;
use crate::{history, milestones, projects, sizes, when};
pub use made_up::{leftovers, many_plans, projects, statuses};

// ── Constants ─────────────────────────────
pub const SCENES: &[Scene] = &[
    ("home", |s| *s = app()),
    ("dark", |s| *s = dark(app())),
    // The window on its way open, and on its way out.
    ("opening", |s| {
        *s = dark(app());
        s.curtain = curtain::State::away();
    }),
    ("closing", |s| {
        *s = dark(app());
        s.window_act = Some(curtain::close);
    }),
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
    ("pinned", |s| *s = pinned()),
    ("pinned-dark", |s| *s = dark(pinned())),
    ("long-name", |s| {
        *s = app();
        let mut projects = projects();
        let dive = projects.iter_mut().find(|p| p.name == "Fish Dive").expect("the game");
        dive.name = "Fish Dive: the deep sea and everything in it".into();
        s.projects.show(Scan { projects });
    }),
    ("window-menu", |s| {
        *s = app();
        s.window_menu = Some((400.0, 24.0));
    }),
    ("window-menu-dark", |s| {
        *s = dark(app());
        s.window_menu = Some((400.0, 24.0));
    }),
    ("broken", |s| {
        *s = broken();
    }),
    ("broken-dark", |s| *s = dark(broken())),
    ("broken-why", |s| {
        *s = dark(broken());
        projects::problems::open(s, "games/godot/swamp/".into());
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
    ("unfinished", |s| {
        *s = app();
        s.projects.filters.unfinished = true;
    }),
    ("cleanup", |s| *s = cleanup()),
    ("cleanup-dark", |s| *s = dark(cleanup())),
    ("cleanup-first", |s| {
        *s = dark(App { cleanup: Default::default(), ..cleanup() });
        s.cleanup.searched(0.42);
    }),
    // Its number grows from 0% to 100% in two seconds.
    ("cleanup-counts", |s| {
        *s = dark(App { cleanup: Default::default(), ..cleanup() });
        s.cleanup.searched(0.0);
        s.window_act = Some(search_goes_on);
    }),
    ("cleanup-again", |s| {
        *s = dark(cleanup());
        s.cleanup.searched(0.42);
    }),
    ("cleanup-stopped", |s| *s = App { cleanup: Default::default(), ..cleanup() }),
    ("cleanup-find", |s| {
        *s = cleanup();
        s.cleanup.look_for("kit worktree");
    }),
    ("cleanup-find-none", |s| {
        *s = dark(cleanup());
        s.cleanup.look_for("nothing like it");
    }),
    // The search ends a second in.
    ("cleanup-comes", |s| {
        *s = dark(App { cleanup: Default::default(), ..cleanup() });
        s.window_act = Some(leftovers_come);
    }),
    ("cleanup-ticked", |s| {
        *s = dark(cleanup());
        s.cleanup.tick(vec!["frameworks/kit/_dump/".into(), "tools/rename/target/".into()]);
    }),
    ("cleanup-asking", |s| {
        *s = dark(cleanup());
        s.cleanup.tick(vec!["frameworks/kit/_dump/".into(), "tools/rename/target/".into()]);
        s.cleanup.ask();
    }),
    ("cleanup-list", |s| *s = cleanup_list()),
    ("cleanup-list-dark", |s| *s = dark(cleanup_list())),
    ("cleanup-nothing", |s| {
        *s = cleanup();
        s.cleanup.show("C:/path/to/WORKSTATION".into(), Vec::new());
    }),
    ("long", |s| *s = long(100)),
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
    // The last commits asked for, and arriving after a second.
    ("commits-coming", |s| {
        *s = overview();
        let panel = s.history.as_mut().expect("the panel");
        let overview = panel.overview.as_mut().expect("an overview");
        (overview.changes, overview.commits) = (Vec::new(), 38);
        panel.loading_commits = true;
        s.window_act = Some(commits_come);
    }),
    ("milestones", |s| {
        *s = app();
        milestones::open(s, "games/godot/swamp/".into(), Some("Server".into()));
    }),
    ("milestones-dark", |s| {
        *s = dark(app());
        milestones::open(s, "games/godot/swamp/".into(), Some("Server".into()));
    }),
    ("milestones-many", |s| {
        *s = dark(planned());
        milestones::open(s, "games/godot/swamp/".into(), Some("Level editor".into()));
    }),
    ("sizes", |s| *s = sized()),
    ("sizes-dark", |s| *s = dark(sized())),
    ("size-bars", |s| *s = barred()),
    ("size-bars-dark", |s| *s = dark(barred())),
    ("sort-by-size", |s| {
        *s = barred();
        s.projects.filters_open = true;
    }),
    ("sizes-measuring", |s| {
        *s = app();
        sizes::open(s);
    }),
    ("sizes-stopped", |s| {
        *s = app();
        s.sizes.open = true;
    }),
    ("settings", |s| *s = in_settings()),
    ("settings-dark", |s| *s = dark(in_settings())),
    ("removing", |s| {
        *s = in_settings();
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

fn search_goes_on(s: &mut App, tx: &mut Tx) {
    let done = (tx.clock() as f32 / 2.0).min(1.0);
    s.cleanup.searched(done);
    tx.animated();
    if done < 1.0 {
        s.window_act = Some(search_goes_on);
        tx.wake_after(Duration::ZERO);
    }
}

fn leftovers_come(s: &mut App, tx: &mut Tx) {
    if tx.clock() < 1.0 {
        s.window_act = Some(leftovers_come);
        return tx.wake_after(Duration::ZERO);
    }
    tx.animated();
    s.cleanup.show("C:/path/to/WORKSTATION".into(), leftovers());
}

fn commits_come(s: &mut App, tx: &mut Tx) {
    if tx.clock() < 1.0 {
        s.window_act = Some(commits_come);
        return tx.wake_after(Duration::ZERO);
    }
    tx.animated();
    history::add_commits(s, made_up::commits(20..38));
}

fn in_settings() -> App {
    let mut s = app();
    s.view = View::Settings;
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

// Two workstations' sizes: each project takes a third of the one before it.
pub fn sized() -> App {
    let mut s = app();
    let projects = projects();
    let paths = projects.iter().map(|p| p.path.clone());
    let bytes = |i: usize| 180_000_000_000 / 3_u64.pow(i as u32);
    let mut of: std::collections::HashMap<_, _> = paths.enumerate().map(|(i, path)| (path, bytes(i))).collect();
    of.insert("frameworks/kit/".into(), 96_000_000_000);
    let work = Sizes { total: 4_200_000_000, ..Sizes::default() };
    s.sizes.show(vec![
        sizes::Measured::new(
            "C:/path/to/WORKSTATION".into(),
            &projects,
            Sizes { total: 412_000_000_000, projects: of },
        ),
        sizes::Measured::new("D:/work".into(), &[], work),
    ]);
    s.sizes.open = true;
    s
}

// What could go from the made-up workstation.
pub fn cleanup() -> App {
    let mut s = app();
    s.view = View::Cleanup;
    s.cleanup.show("C:/path/to/WORKSTATION".into(), leftovers());
    s
}

fn cleanup_list() -> App {
    let mut s = cleanup();
    let own = |name: &str, beside: &str| Own { name: name.into(), beside: beside.into() };
    s.settings.cleanup.own = vec![own("*.bak", ""), own("captures", "game.json")];
    s.cleanup.editing = true;
    s
}

// The list by size, with bars.
pub fn barred() -> App {
    let mut s = sized();
    s.sizes.open = false;
    s.projects.filters.sort = SortBy::Size;
    s.projects.expanded = ["frameworks/kit/"].map(String::from).into();
    s
}

// A home and an app at the top of the list.
fn pinned() -> App {
    let mut s = app();
    let pins = ["games/godot/swamp/", "apps/desktop/workstation/"].map(String::from).to_vec();
    s.settings.pins.insert("C:/path/to/WORKSTATION".into(), pins);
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
    s.projects.show(Scan { projects: projects() });
    s.projects.git = statuses();
    s
}

/// How often a window at rest still wakes up for what it was asked to wait for.
#[cfg(test)]
pub fn waits(rt: &mut iro_ui::rune::Runtime<App>) -> usize {
    let mut waits = 0;
    while let Some(due) = rt.wake_deadline() {
        waits += 1;
        assert!(waits < 1000, "it never rests");
        // Just past it, as the clock rounds.
        rt.frame((due - rt.clock()).max(0.0) + 1e-6);
    }
    waits
}

/// The window with `n` more tools: "tool 0" to the last.
pub fn long(n: usize) -> App {
    let mut s = app();
    let mut projects = projects();
    let tool = projects.iter().find(|p| p.path == "tools/rename/").expect("the tool").clone();
    projects.extend((0..n).map(|i| Project {
        path: format!("tools/tool-{i}/"),
        name: format!("tool {i}"),
        ..tool.clone()
    }));
    s.projects.show(Scan { projects });
    s
}

/// The window with two projects whose `.workstation` isn't right.
pub fn broken() -> App {
    let mut s = app();
    let mut projects = projects();
    let mut break_it = |path: &str, problems: &[&str]| {
        let p = projects.iter_mut().find(|p| p.path == path).expect("the project");
        (p.tracks, p.problems) = (Vec::new(), problems.iter().map(|s| s.to_string()).collect());
    };
    let swamp = [
        "\"milestones\" isn't a known field",
        "Server: \"description\" is missing",
        "Server, S2 World server: has both \"done\" and \"steps\"",
        "Server, S3 Combat, S3b Damage: \"done\" must be true or false",
    ];
    break_it("games/godot/swamp/", &swamp);
    break_it("games/roblox/fish-dive/", &["the file isn't valid JSON (expected `,` or `}` at line 3 column 5)"]);
    s.projects.show(Scan { projects });
    s
}

/// The window with more plans in one project than its panel is wide.
pub fn planned() -> App {
    let mut s = app();
    let mut projects = projects();
    projects.iter_mut().find(|p| p.path == "games/godot/swamp/").expect("the game").tracks = many_plans();
    s.projects.show(Scan { projects });
    s
}

/// The window before any workstation is added.
pub fn empty() -> App {
    let mut s = app();
    s.workstations.listing = Some(Listing::default());
    s
}
