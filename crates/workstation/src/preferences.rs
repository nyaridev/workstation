//! Preferences: changes the saved settings from the window. The change shows at once and is saved in the background; one
//! that can't be saved goes back and says why.

// ── Imports ───────────────────────────────
use std::path::Path;

use iro_ui::rune::{ColorScheme, Tx};
use workstation_core::settings::{self, Look, Preferences, Settings, Theme};

use crate::app::App;
use crate::system::start;

// ── Private helpers ───────────────────────
/// Shows `changed` and runs `save`.
fn change(s: &mut App, changed: Settings, save: impl FnOnce(&Path) -> Result<Settings, String> + Send + 'static) {
    let before = std::mem::replace(&mut s.settings, changed);
    s.jobs.run(
        "save settings",
        move |config| save(&config),
        move |s, saved, tx| {
            if let Err(error) = saved {
                s.settings = before;
                s.fail("Couldn't save the settings", error, tx);
            }
        },
    );
}

// ── Public API ────────────────────────────
/// Makes the system's own parts of the window (its title bar, its menus) light or dark too, whenever the theme changes.
pub fn poll(s: &mut App, tx: &mut Tx) {
    let theme = s.settings.look.theme;
    if s.painted == Some(theme) {
        return;
    }
    s.painted = Some(theme);
    tx.set_color_scheme(match theme {
        Theme::System => ColorScheme::System,
        Theme::Light => ColorScheme::Light,
        Theme::Dark => ColorScheme::Dark,
    });
}

/// Changes how the window looks.
pub fn set_look(s: &mut App, look: Look) {
    let changed = Settings { look: look.clone(), ..s.settings.clone() };
    change(s, changed, move |config| settings::set_look(config, look));
}

/// Changes how the app starts, closes and updates.
pub fn set_preferences(s: &mut App, preferences: Preferences) {
    let changed = Settings { preferences: preferences.clone(), ..s.settings.clone() };
    let entry = (preferences.start_with_system != s.settings.preferences.start_with_system)
        .then_some(preferences.start_with_system);
    change(s, changed, move |config| {
        if let Some(on) = entry {
            start::sync(on)?;
        }
        settings::set_preferences(config, preferences)
    });
}
