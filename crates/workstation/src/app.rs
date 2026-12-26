//! App: what the window shows, and how its slow work runs: reading disks and running git happen off the UI thread, and
//! their answers come back to the state.

// ── Imports ───────────────────────────────
use std::path::PathBuf;

use iro_ui::rune::{AppHandle, Tx, task};
use iro_ui::{Toast, ToastTone, Toasts};
use workstation_core::settings::Settings;

use crate::{history, milestones, preferences, projects, update, workstations};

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
            update: update::State::default(),
            toasts: Toasts::default(),
        }
    }

    /// Reads everything the window opens with.
    pub fn start(&mut self, tx: &mut Tx) {
        preferences::apply_theme(self, tx);
        workstations::load(self);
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

/// Closes the window; without "Close to tray" that ends the app.
pub fn close(s: &mut App, tx: &mut Tx) {
    if s.settings.preferences.close_to_tray { tx.close_window() } else { tx.quit() }
}

/// The window came to the front, or left it.
pub fn focused(s: &mut App, front: bool, _: &mut Tx) {
    if front {
        projects::refresh(s);
    }
}

/// Runs after every event and whenever something's time is up; says whether the window changed.
pub fn poll(s: &mut App, now: f64, tx: &mut Tx) -> bool {
    let toasts = s.toasts.poll(now, tx);
    projects::poll(s, now, tx) | toasts
}
