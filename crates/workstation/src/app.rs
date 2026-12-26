//! App: what the window shows, and how its slow work runs: reading disks and running git happen off the UI thread, and
//! their answers come back to the state.

// ── Imports ───────────────────────────────
use std::path::PathBuf;

use iro_ui::Toasts;
use iro_ui::rune::{AppHandle, Tx, task};
use workstation_core::settings::Settings;

use crate::{preferences, update, workstations};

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
}

impl App {
    pub fn new(jobs: Jobs, settings: Settings, frame: Frame) -> App {
        App {
            jobs,
            settings,
            frame,
            view: View::default(),
            workstations: workstations::State::default(),
            update: update::State::default(),
            toasts: Toasts::default(),
        }
    }

    /// Reads everything the window opens with.
    pub fn start(&mut self, tx: &mut Tx) {
        preferences::apply_theme(self, tx);
        workstations::load(self);
    }
}

/// Closes the window; without "Close to tray" that ends the app.
pub fn close(s: &mut App, tx: &mut Tx) {
    if s.settings.preferences.close_to_tray { tx.close_window() } else { tx.quit() }
}

/// Runs whenever something's time is up; says whether the window changed.
pub fn poll(s: &mut App, now: f64, tx: &mut Tx) -> bool {
    s.toasts.poll(now, tx)
}
