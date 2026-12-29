//! App: what the window shows, and how its slow work runs: reading disks and running git happen off the UI thread, and
//! their answers come back to the state.

// ── Imports ───────────────────────────────
use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{Sender, channel};
use std::thread;

use iro_ui::rune::{AppHandle, LaunchArgs, Tx, WakeKey, task};
use iro_ui::{Toast, ToastTone, Toasts};
use workstation_core::release;
use workstation_core::settings::{Settings, Theme};

use crate::config;
use crate::shell::{curtain, text_menu};
use crate::system::taskbar::{self, Pick};
use crate::system::{edge, start};
use crate::{cleanup, history, milestones, panels, preferences, projects, settings, sizes, update, workstations};

// ── Constants ─────────────────────────────
/// The waits that many events in a row ask for, each instead of the one before. Kept together, as no two may share a number.
pub const SNAPPED: WakeKey = WakeKey::new(0);
pub const RESTED: WakeKey = WakeKey::new(1);
pub const SETTLED: WakeKey = WakeKey::new(2);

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
    Cleanup,
    Settings,
}

/// A named state of the window, for a picture.
pub type Scene = (&'static str, fn(&mut App));

/// Everything the window shows.
pub struct App {
    pub jobs: Jobs,
    pub settings: Settings,
    pub saving: preferences::State,
    /// The frame the window got at start; a changed setting applies at the next one.
    pub frame: Frame,
    /// The window is snapped to a part of the screen.
    pub snapped: bool,
    pub view: View,
    pub workstations: workstations::State,
    pub projects: projects::State,
    /// The list's columns that follow the window's width.
    pub spread: Rc<projects::Spread>,
    pub history: Option<history::State>,
    pub milestones: Option<milestones::State>,
    pub sizes: sizes::State,
    pub cleanup: cleanup::State,
    pub settings_page: settings::State,
    /// The copy buttons showing their check.
    pub copies: history::Copies,
    /// How wide the side panels are, and one just dragged to another width.
    pub widths: panels::Widths,
    pub resized: Option<panels::Resized>,
    /// Whether the view runs at each step of a resize (`shell::view`).
    pub follows_size: Cell<bool>,
    /// The theme the system's own parts of the window have; `None` before the first poll.
    pub painted: Option<Theme>,
    pub update: update::State,
    pub toasts: Toasts,
    /// Where the header's right-click menu is open.
    pub window_menu: Option<(f32, f32)>,
    /// What was picked there, done at the next poll: the menu can't reach the window.
    pub window_act: Option<fn(&mut App, &mut Tx)>,
    /// How the window opens and closes.
    pub curtain: curtain::State,
    /// The right-click menu of a text field or of selected text.
    pub text_menu: Option<text_menu::State>,
}

/// Runs work off the UI thread. A window on made-up data (a scene, a test) has none, so nothing there touches the disk.
#[derive(Clone, Default)]
pub struct Jobs(Option<Live>);

#[derive(Clone)]
struct Live {
    window: AppHandle<App>,
    /// Where the settings and the workstation list are saved.
    config: PathBuf,
    /// Takes what's to be saved, in order.
    saves: Sender<Save>,
}

type Save = Box<dyn FnOnce() + Send>;

// ── Private helpers ───────────────────────
/// Runs `work`. One that crashes ends as an error like any other: Rune only ends its task without a word, and whoever
/// waits for the answer would wait forever.
fn to_its_end<T>(work: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(work)).unwrap_or_else(|_| Err("An error in Workstation stopped it.".into()))
}

/// Runs what it's sent one after the other, so the last change is the one that stays.
fn saver() -> Sender<Save> {
    let (saves, asked) = channel::<Save>();
    let run = move || asked.into_iter().for_each(|save| save());
    if let Err(error) = thread::Builder::new().name("saves".into()).spawn(run) {
        eprintln!("workstation: can't start saving: {error}");
    }
    saves
}

impl Live {
    fn job<T: Send + 'static>(
        self,
        work: impl FnOnce(PathBuf) -> Result<T, String> + Send + 'static,
        done: impl FnOnce(&mut App, Result<T, String>, &mut Tx) + Send + 'static,
    ) -> impl FnOnce() + Send + 'static {
        let Live { window, config, .. } = self;
        move || {
            let answer = to_its_end(|| work(config));
            window.update(move |s, tx| done(s, answer, tx));
        }
    }
}

// ── Public API ────────────────────────────
impl Jobs {
    pub fn new(window: AppHandle<App>, config: PathBuf) -> Jobs {
        Jobs(Some(Live { window, config, saves: saver() }))
    }

    /// Runs `work` with the config folder in the background, then `done` with its answer on the UI thread, also when
    /// `work` crashed.
    pub fn run<T: Send + 'static>(
        &self,
        name: &'static str,
        work: impl FnOnce(PathBuf) -> Result<T, String> + Send + 'static,
        done: impl FnOnce(&mut App, Result<T, String>, &mut Tx) + Send + 'static,
    ) {
        let Some(live) = self.0.clone() else { return };
        if let Err(error) = task::spawn(name, live.job(work, done)) {
            eprintln!("workstation: can't start {name}: {error}");
        }
    }

    /// The same for work that saves something: it runs after every save asked for before it. Says whether it will run.
    pub fn save<T: Send + 'static>(
        &self,
        work: impl FnOnce(PathBuf) -> Result<T, String> + Send + 'static,
        done: impl FnOnce(&mut App, Result<T, String>, &mut Tx) + Send + 'static,
    ) -> bool {
        let Some(live) = self.0.clone() else { return false };
        live.saves.clone().send(Box::new(live.job(work, done))).is_ok()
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
            widths: panels::Widths::new(&settings),
            saving: preferences::State::of(&settings),
            settings,
            frame,
            snapped: false,
            view: View::default(),
            workstations: workstations::State::default(),
            projects: projects::State::default(),
            spread: Rc::new(projects::Spread::new()),
            history: None,
            milestones: None,
            sizes: sizes::State::default(),
            cleanup: cleanup::State::default(),
            settings_page: settings::State::default(),
            copies: history::Copies::new(),
            resized: None,
            follows_size: Cell::new(true),
            painted: None,
            update: update::State::default(),
            toasts: Toasts::default(),
            window_menu: None,
            window_act: None,
            curtain: curtain::State::default(),
            text_menu: None,
        }
    }

    /// Reads everything the window opens with.
    pub fn start(&mut self, _: &mut Tx) {
        workstations::load(self);
        self.update.can_update = config::INSTALLED;
        self.update.by_hand = release::by_hand();
        let clean = |config: PathBuf| {
            release::clean(&update::folder(&config));
            Ok(())
        };
        self.jobs.run("clean up", clean, |_, _, _| {});
        self.jobs.save(
            |config| Ok(start::restore(&config)),
            |s, chosen, _| {
                if let Ok(Some(saved)) = chosen {
                    preferences::start_chosen(s, saved);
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

/// Does what was picked in the taskbar button's or the tray icon's menu.
pub fn pick(s: &mut App, pick: Pick, tx: &mut Tx) {
    match pick {
        Pick::Project(path) => projects::show(s, path, tx),
        Pick::Settings => s.view = View::Settings,
        Pick::Quit => curtain::quit(s, tx),
    }
}

/// Workstation was started again while it runs: it comes to the front, with what that start asked for.
pub fn started_again(s: &mut App, start: LaunchArgs, tx: &mut Tx) {
    let picked = taskbar::picked(start.args.into_iter().filter_map(|arg| arg.into_string().ok()));
    open_with(s, picked, tx);
}

/// Brings the window to the front and does what was picked; Quit leaves it as it is.
pub fn open_with(s: &mut App, picked: Option<Pick>, tx: &mut Tx) {
    if picked != Some(Pick::Quit)
        && let Some(window) = s.jobs.window()
    {
        curtain::stay(s);
        window.open();
    }
    if let Some(picked) = picked {
        pick(s, picked, tx);
    }
}

/// The window closed, however it was: without "Close to tray" that ends the app.
pub fn closed(s: &mut App, tx: &mut Tx) {
    curtain::closed(s);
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
    let acted = s.window_act.take().map(|act| act(s, tx)).is_some();
    text_menu::poll(s, tx);
    panels::poll(s, now, tx);
    let toasts = s.toasts.poll(now, tx);
    update::poll(s, now, tx);
    let snapped = std::mem::replace(&mut s.snapped, edge::snapped()) != s.snapped;
    let curtain = curtain::poll(s, now, tx);
    projects::poll(s, now, tx) | history::poll(s, now, tx) | toasts | snapped | curtain | acted
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use iro_ui::rune::{self, AppSpec};

    use super::*;

    #[test]
    fn a_crashed_job_still_answers() {
        assert_eq!(to_its_end(|| Ok(7)), Ok(7));
        let crash = || -> Result<(), String> { panic!("a file nobody can read") };
        assert_eq!(to_its_end(crash), Err("An error in Workstation stopped it.".into()));
    }

    #[test]
    fn saves_run_in_the_order_they_were_asked_for_also_after_one_that_crashes() {
        let window = rune::App::new(AppSpec::without_init("saves", (820.0, 560.0), crate::shell::view)).handle();
        let jobs = Jobs::new(window, PathBuf::new());
        let (tell, told) = channel();
        for i in 0..20_u64 {
            let tell = tell.clone();
            let work = move |_| -> Result<(), String> {
                // The first ones take longest, so any that didn't wait would overtake them.
                thread::sleep(Duration::from_millis(5_u64.saturating_sub(i)));
                tell.send(i).unwrap();
                assert_ne!(i, 3, "one of them crashes");
                Ok(())
            };
            assert!(jobs.save(work, |_, _, _| {}));
        }
        drop(tell);
        assert_eq!(told.iter().collect::<Vec<_>>(), (0..20).collect::<Vec<_>>());
    }
}
