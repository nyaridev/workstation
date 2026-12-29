//! Preferences: changes the saved settings from the window. A change shows at once and is saved in the background, one
//! after the other. One that can't be saved says why and goes back; the changes after it stay.

// ── Imports ───────────────────────────────
use std::path::Path;

use iro_ui::rune::{ColorScheme, Spring, Tx};
use workstation_core::settings::{self, Cleanup, Look, Preferences, Settings, Theme};

use crate::app::App;
use crate::projects;
use crate::system::start;

// ── Constants ─────────────────────────────
const REFUSED: &str = "Couldn't save the settings";

// ── State ─────────────────────────────────
/// What's saved, and the changes on their way there.
pub struct State {
    /// The settings as they were last saved.
    saved: Settings,
    /// How many saves are under way.
    left: u32,
    /// One of them couldn't be saved.
    refused: bool,
}

impl State {
    pub fn of(settings: &Settings) -> State {
        State { saved: settings.clone(), left: 0, refused: false }
    }
}

// ── Private helpers ───────────────────────
/// A save ended. Once the last one has, the window goes back to what's saved if one was refused.
fn ended(s: &mut App, answer: Result<Settings, String>, refused: Option<&str>, tx: &mut Tx) {
    s.saving.left -= 1;
    match (answer, refused) {
        (Ok(saved), _) => s.saving.saved = saved,
        (Err(error), Some(what)) => {
            s.saving.refused = true;
            s.fail(what, error, tx);
        }
        (Err(_), None) => {}
    }
    if s.saving.left == 0 && std::mem::take(&mut s.saving.refused) {
        s.settings = s.saving.saved.clone();
        projects::pins::show_in_taskbar(s);
    }
}

/// Takes the preferences asked for. `entry` is whether to start with the system, if that's what changed: one the system
/// just refused mustn't come along with the next change.
fn take(saved: &mut Preferences, asked: Preferences, entry: Option<bool>) {
    *saved = Preferences { start_with_system: entry.unwrap_or(saved.start_with_system), ..asked };
}

// ── Public API ────────────────────────────
/// Saves a change the window already shows. `refused` says what failed when it can't be saved; without it that goes
/// unsaid, as it only costs the change at the next start.
pub fn save(
    s: &mut App,
    refused: Option<&'static str>,
    save: impl FnOnce(&Path) -> Result<Settings, String> + Send + 'static,
) {
    let asked = s.jobs.save(move |config| save(&config), move |s, answer, tx| ended(s, answer, refused, tx));
    s.saving.left += u32::from(asked);
}

/// The installer's choice about starting with the system was saved.
pub fn start_chosen(s: &mut App, saved: Settings) {
    s.settings.preferences.start_with_system = saved.preferences.start_with_system;
    s.saving.saved = saved;
}

/// Makes the system's own parts of the window (its title bar, its menus) light or dark too, whenever the theme changes,
/// and eases the window into the change.
pub fn poll(s: &mut App, tx: &mut Tx) {
    let theme = s.settings.look.theme;
    if s.painted == Some(theme) {
        return;
    }
    if s.painted.replace(theme).is_some() {
        // Every surface at one speed: each part's own would leave some of the window behind for a moment.
        tx.color_motion(Spring::new(0.24, 0.0));
    }
    tx.set_color_scheme(match theme {
        Theme::System => ColorScheme::System,
        Theme::Light => ColorScheme::Light,
        Theme::Dark => ColorScheme::Dark,
    });
}

/// Changes how the window looks.
pub fn set_look(s: &mut App, look: Look) {
    s.settings.look = look.clone();
    save(s, Some(REFUSED), move |config| settings::set_look(config, look));
}

/// Changes what Cleanup looks for.
pub fn set_cleanup(s: &mut App, cleanup: Cleanup) {
    s.settings.cleanup = cleanup.clone();
    save(s, Some(REFUSED), move |config| settings::set_cleanup(config, cleanup));
}

/// Changes how the app starts, closes and updates.
pub fn set_preferences(s: &mut App, preferences: Preferences) {
    let before = std::mem::replace(&mut s.settings.preferences, preferences.clone());
    let entry = Some(preferences.start_with_system).filter(|on| *on != before.start_with_system);
    save(s, Some(REFUSED), move |config| {
        if let Some(on) = entry {
            start::sync(on)?;
        }
        let saved = settings::set_preferences(config, |saved| take(saved, preferences, entry));
        // The entry goes back with the switch.
        if let (Err(_), Some(on)) = (&saved, entry) {
            let _ = start::sync(!on);
        }
        saved
    });
}

#[cfg(test)]
mod tests {
    use iro_ui::rune::{Env, Runtime};

    use super::*;
    use crate::fake;

    #[test]
    fn a_refused_change_goes_back_and_the_ones_after_it_stay() {
        let mut rt = Runtime::new(fake::app(), crate::shell::view, (1200.0, 780.0), Env::new(false, 1.0));
        rt.update(|s, tx| {
            s.saving = State::of(&s.settings);
            let old = s.settings.look.theme;
            // Two quick changes: the first is refused while the second is on its way.
            s.settings.look.theme = Theme::Dark;
            s.settings.preferences.close_to_tray = false;
            s.saving.left = 2;
            ended(s, Err("The disk is full.".into()), Some(REFUSED), tx);
            assert!(!s.settings.preferences.close_to_tray, "the newer change stays on screen");
            let mut saved = s.saving.saved.clone();
            saved.preferences.close_to_tray = false;
            ended(s, Ok(saved), Some(REFUSED), tx);
            assert_eq!((s.settings.look.theme, s.settings.preferences.close_to_tray), (old, false));
        });
    }

    #[test]
    fn a_refused_start_entry_does_not_come_along_with_the_next_change() {
        let mut saved = Preferences { start_with_system: false, ..Preferences::default() };
        let shown = Preferences { start_with_system: true, close_to_tray: false, ..Preferences::default() };
        take(&mut saved, shown.clone(), None);
        assert_eq!((saved.start_with_system, saved.close_to_tray), (false, false));
        take(&mut saved, shown, Some(true));
        assert!(saved.start_with_system);
    }
}
