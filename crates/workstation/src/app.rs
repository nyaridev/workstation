//! App: what the window shows, and how its slow work runs: reading disks and running git happen off the UI thread, and
//! their answers come back to the state.

// ── Imports ───────────────────────────────
use std::path::PathBuf;

use iro_ui::rune::{AppHandle, Tx, task};
use iro_ui::{Toast, ToastTone, Toasts};
use workstation_core::release;
use workstation_core::settings::{Settings, Theme};

use crate::config;
use crate::system::start;
use crate::{history, milestones, panels, preferences, projects, settings, update, workstations};

// ── Types ─────────────────────────────────
/// How the window is framed: `Custom` draws its own title bar, `Overlay` has macOS's buttons over the header,
/// `Native` has the system's title bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frame {
    Custom,
    Overlay,
    Native,
}

/// The pages the header switches between.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    #[default]
    Projects,
    Settings,
}

/// A named state of the window, for a picture.
pub type Scene = (&'static str, fn(&mut App));

/// Everything the window shows.
pub struct App {
    pub jobs: Jobs,
    pub settings: Settings,
    /// The frame the window got at start; a changed setting applies at the next one.
    pub frame: Frame,
    pub view: View,
    pub workstations: workstations::State,
    pub projects: projects::State,
    pub history: Option<history::State>,
    pub milestones: Option<milestones::State>,
    pub settings_page: settings::State,
    /// The copy buttons showing their check.
    pub copies: history::Copies,
    /// A side panel just dragged to another width.
    pub resized: Option<panels::Resized>,
    /// The theme the system's own parts of the window have; `None` before the first poll.
    pub painted: Option<Theme>,
    pub update: update::State,
    pub toasts: Toasts,
}

/// Runs work off the UI thread. A window on made-up data (a scene, a test) has none, so nothing there touches the disk.
#[derive(Clone, Default)]
pub struct Jobs(Option<Live>);

#[derive(Clone)]
struct Live {
    window: AppHandle<App>,
    /// Where the settings and the workstation list are saved.
    config: PathBuf,
}

// ── Public API ────────────────────────────
impl Jobs {
    pub fn new(window: AppHandle<App>, config: PathBuf) -> Jobs {
        Jobs(Some(Live { window, config }))
    }

    /// Runs `work` with the config folder in the background, then `done` with its answer on the UI thread.
    pub fn run<T: Send + 'static>(
        &self,
        name: &'static str,
        work: impl FnOnce(PathBuf) -> T + Send + 'static,
        done: impl FnOnce(&mut App, T, &mut Tx) + Send + 'static,
    ) {
        let Some(Live { window, config }) = self.0.clone() else { return };
        let job = move || {
            let answer = work(config);
            window.update(move |s, tx| done(s, answer, tx));
        };
        if let Err(error) = task::spawn(name, job) {
            eprintln!("workstation: can't start {name}: {error}");
        }
    }

    /// The window, for work that reports how far it is; `None` on made-up data.
    pub fn window(&self) -> Option<AppHandle<App>> {
        self.0.as_ref().map(|live| live.window.clone())
    }

    /// What another thread calls to have `then` run on the UI thread, as often as it likes.
    pub fn reporter(&self, then: fn(&mut App, &mut Tx)) -> impl Fn() + Send + 'static {
        let live = self.0.clone();
        move || {
            if let Some(live) = &live {
                live.window.update(then);
            }
        }
    }
}

impl App {
    pub fn new(jobs: Jobs, settings: Settings, frame: Frame) -> App {
        App {
            jobs,
            settings,
            frame,
            view: View::default(),
            workstations: workstations::State::default(),
            projects: projects::State::default(),
            history: None,
            milestones: None,
            settings_page: settings::State::default(),
            copies: history::Copies::new(),
            resized: None,
            painted: None,
            update: update::State::default(),
            toasts: Toasts::default(),
        }
    }

    /// Reads everything the window opens with.
    pub fn start(&mut self, _: &mut Tx) {
        workstations::load(self);
        self.update.can_update = config::INSTALLED;
        self.update.by_hand = release::by_hand();
        self.jobs.run("clean up", |config| release::clean(&update::folder(&config)), |_, _, _| {});
        self.jobs.run(
            "start entry",
            |config| start::restore(&config),
            |s, chosen, _| {
                if let Some(preferences) = chosen {
                    s.settings.preferences = preferences;
                }
            },
        );
    }

    /// Says for a moment that something was done.
    pub fn done(&mut self, what: impl Into<String>, tx: &mut Tx) {
        self.toasts.show(Toast::new(what).tone(ToastTone::Success), tx.clock());
    }

    /// Says for a moment that something failed, and why.
    pub fn fail(&mut self, what: impl Into<String>, why: String, tx: &mut Tx) {
        self.toasts.show(Toast::new(what).description(why).tone(ToastTone::Error), tx.clock());
    }
}

/// The window closed, however it was: without "Close to tray" that ends the app.
pub fn closed(s: &mut App, tx: &mut Tx) {
    if !s.settings.preferences.close_to_tray {
        tx.quit();
    }
}

/// The window came to the front, or left it.
pub fn focused(s: &mut App, front: bool, _: &mut Tx) {
    if front {
        projects::refresh(s);
        history::refresh(s);
    }
}

/// Runs after every event and whenever something's time is up; says whether the window changed.
pub fn poll(s: &mut App, now: f64, tx: &mut Tx) -> bool {
    preferences::poll(s, tx);
    panels::poll(s, now, tx);
    let toasts = s.toasts.poll(now, tx);
    update::poll(s, now, tx);
    projects::poll(s, now, tx) | history::poll(s, now, tx) | toasts
}
