//! Update: the app's own updates from its GitHub releases. It checks after the start and every 6 hours while "Check for
//! updates" is on, and when the user asks; installing runs only on the user's click. The notice under the header and
//! Settings → About show where it stands.

// ── Imports ───────────────────────────────
use std::path::{Path, PathBuf};
use std::time::Duration;

use iro_ui::rune::Tx;
use iro_ui::{Button, Size, Variant};
use workstation_core::release::{self, Release};

use crate::app::App;
use crate::when;

// ── Constants ─────────────────────────────
/// The first check waits for the window to settle, in seconds.
const FIRST: f64 = 10.0;
const EVERY: f64 = 6.0 * 60.0 * 60.0;

// ── Types ─────────────────────────────────
/// What the updater is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Checking,
    /// How much of the update has downloaded, 0 to 1, once that's known.
    Downloading(Option<f32>),
    Installing,
}

/// The running version and what GitHub has.
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub current: String,
    /// A newer version, once a check found one.
    pub latest: Option<String>,
    pub step: Option<Step>,
    /// Why the last check or install failed.
    pub error: Option<String>,
    /// An installed build; a development run never checks.
    pub can_update: bool,
    /// This system can't replace the app itself, so installing opens the download page.
    pub by_hand: bool,
    /// When the last check finished, in Unix seconds.
    pub checked_at: Option<u64>,
    /// The newer release as it was signed, to download it by.
    release: Option<Release>,
    /// When the next check is due on the app's clock.
    next: Option<f64>,
    /// The version the user put off with "Later", until the next start.
    pub put_off: Option<String>,
}

impl Default for State {
    fn default() -> State {
        State {
            current: env!("CARGO_PKG_VERSION").into(),
            latest: None,
            step: None,
            error: None,
            can_update: false,
            by_hand: false,
            checked_at: None,
            release: None,
            next: None,
            put_off: None,
        }
    }
}

impl State {
    /// The newer version the notice shows, if it shows.
    pub fn offered(&self) -> Option<&str> {
        self.latest.as_deref().filter(|latest| self.can_update && self.put_off.as_deref() != Some(latest))
    }

    /// The notice's words for where the update is.
    pub fn line(&self, latest: &str) -> String {
        match self.step {
            Some(Step::Downloading(Some(done))) => {
                format!("Downloading Workstation {latest} {}%", (done * 100.0).round())
            }
            Some(Step::Downloading(None)) => format!("Downloading Workstation {latest}"),
            Some(Step::Installing) => "Installing; Workstation restarts".into(),
            _ => format!("Workstation {latest} is out. You have {}.", self.current),
        }
    }

    /// One line on where updates stand, for Settings.
    pub fn standing(&self, now: i64) -> String {
        if !self.can_update {
            return "Development builds don't update.".into();
        }
        match (self.step, &self.error, &self.latest, self.checked_at) {
            (Some(Step::Checking), ..) => "Checking for updates".into(),
            (Some(_), _, latest, _) => self.line(latest.as_deref().unwrap_or_default()),
            (_, Some(error), ..) => error.clone(),
            (_, _, Some(latest), _) => format!("Workstation {latest} is out."),
            (_, _, _, Some(at)) => {
                let ago = when::ago(at as i64, now).unwrap_or_else(|| "over a month ago".into());
                format!("Up to date. Checked {ago}.")
            }
            _ => "Not checked yet.".into(),
        }
    }

    /// Whether an update is on its way in.
    pub fn busy(&self) -> bool {
        matches!(self.step, Some(Step::Downloading(_) | Step::Installing))
    }

    /// Takes a check's answer.
    fn checked(&mut self, found: Result<Option<Release>, String>) {
        self.step = None;
        match found {
            Ok(release) => {
                (self.checked_at, self.error) = (Some(when::now() as u64), None);
                self.latest = release.as_ref().map(|release| release.version.clone());
                self.release = release;
            }
            // What an earlier check found is still there.
            Err(error) => self.error = Some(error),
        }
    }
}

// ── Public API ────────────────────────────
/// Where a downloaded installer waits, in the app's own folder.
pub fn folder(config: &Path) -> PathBuf {
    config.join("update")
}

/// Looks for a newer version, unless this build can't update or the updater is busy.
pub fn check(s: &mut App) {
    if !s.update.can_update || s.update.step.is_some() {
        return;
    }
    (s.update.step, s.update.error) = (Some(Step::Checking), None);
    let current = s.update.current.clone();
    s.jobs.run("check for updates", move |_| release::check(&current), |s, found, _| s.update.checked(found));
}

/// Checks after the start and every 6 hours while "Check for updates" is on.
pub fn poll(s: &mut App, now: f64, tx: &mut Tx) {
    if !s.update.can_update || s.jobs.window().is_none() {
        return;
    }
    let next = *s.update.next.get_or_insert(now + FIRST);
    if now >= next {
        s.update.next = Some(now + EVERY);
        if s.settings.preferences.check_for_updates {
            check(s);
        }
    }
    tx.wake_after(Duration::from_secs_f64((s.update.next.unwrap_or(next) - now).max(0.0)));
}

/// Downloads the release a check found, starts its installer and quits, so it can take this version's place; opens the
/// download page where the app can't replace itself.
fn install(s: &mut App, tx: &mut Tx) {
    if s.update.by_hand {
        if let Err(error) = tx.open_url(&release::page()) {
            s.update.error = Some(format!("Couldn't open the download page: {error}"));
        }
        return;
    }
    let Some((release, window)) = s.update.release.clone().zip(s.jobs.window()) else { return };
    if s.update.step.is_some() {
        return;
    }
    (s.update.step, s.update.error) = (Some(Step::Downloading(None)), None);
    let work = move |config: PathBuf| {
        let (mut told, shown) = (0, window.clone());
        let report = move |done: f32| {
            let percent = (done * 100.0) as u32;
            if percent > told {
                told = percent;
                shown.update(move |s, _| s.update.step = Some(Step::Downloading(Some(percent as f32 / 100.0))));
            }
        };
        let file = release::download(&release, &folder(&config), report)?;
        window.update(|s, _| s.update.step = Some(Step::Installing));
        release::install(&file)
    };
    s.jobs.run("update", work, |s, installed, tx| {
        match installed {
            // On Windows the installer opens the new version; an AppImage is in place already.
            Ok(()) if cfg!(windows) => tx.quit(),
            Ok(()) => tx.relaunch(),
            Err(error) => (s.update.step, s.update.error) = (None, Some(error)),
        }
    });
}

/// The button that installs the newer version, or opens its page where the app can't replace itself.
pub fn install_button(state: &State) -> Button {
    Button::new(if state.by_hand { "Download" } else { "Update and restart" })
        .key("install-update")
        .size(Size::Sm)
        .variant(Variant::Primary)
        .loading(state.busy())
        .disabled(state.step.is_some())
        .on_press(install)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_say_where_updates_stand() {
        let mut s = State::default();
        assert_eq!(s.standing(0), "Development builds don't update.");
        s.can_update = true;
        assert_eq!(s.standing(0), "Not checked yet.");
        s.checked_at = Some(1000);
        assert_eq!(s.standing(1600), "Up to date. Checked 10 min ago.");
        s.latest = Some("9.0.0".into());
        assert_eq!(s.standing(1600), "Workstation 9.0.0 is out.");
        s.error = Some("No network.".into());
        assert_eq!(s.standing(1600), "No network.");
        s.step = Some(Step::Checking);
        assert_eq!(s.standing(1600), "Checking for updates");
    }

    #[test]
    fn a_found_update_stays_when_a_later_check_fails() {
        let release: Release = serde_json::from_str(r#"{ "version": "9.0.0", "files": {} }"#).unwrap();
        let mut s = State { can_update: true, ..State::default() };
        s.checked(Ok(Some(release.clone())));
        let at = s.checked_at;
        s.checked(Err("No network.".into()));
        assert_eq!((s.offered(), &s.release), (Some("9.0.0"), &Some(release)));
        assert_eq!((s.error.as_deref(), s.checked_at), (Some("No network."), at));
        s.checked(Ok(None));
        assert_eq!((s.offered(), &s.release, &s.error), (None, &None, &None), "GitHub says it's gone");
    }

    #[test]
    fn a_newer_version_shows_until_its_put_off() {
        let mut s = State { latest: Some("9.0.0".into()), can_update: true, ..State::default() };
        assert_eq!(s.offered(), Some("9.0.0"));
        s.put_off = Some("9.0.0".into());
        assert_eq!(s.offered(), None);
        s.latest = Some("9.1.0".into());
        assert_eq!(s.offered(), Some("9.1.0"), "a still newer one shows again");
        s.can_update = false;
        assert_eq!(s.offered(), None);
    }

    #[test]
    fn the_line_says_where_the_update_is() {
        let mut s = State { current: "2.0.0".into(), ..State::default() };
        assert_eq!(s.line("2.1.0"), "Workstation 2.1.0 is out. You have 2.0.0.");
        s.step = Some(Step::Downloading(Some(0.4)));
        assert_eq!(s.line("2.1.0"), "Downloading Workstation 2.1.0 40%");
        s.step = Some(Step::Downloading(None));
        assert_eq!(s.line("2.1.0"), "Downloading Workstation 2.1.0");
    }
}
