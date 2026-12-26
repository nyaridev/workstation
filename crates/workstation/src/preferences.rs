//! Preferences: changes the saved settings from the window. The change shows at once and is saved in the background; one
//! that can't be saved goes back and says why.

// ── Imports ───────────────────────────────
use iro_ui::rune::{ColorScheme, Tx};
use iro_ui::{Toast, ToastTone};
use workstation_core::settings::{self, Look, Settings, Theme};

use crate::app::App;

// ── Private helpers ───────────────────────
fn saved(s: &mut App, answer: Result<Settings, String>, before: Settings, tx: &mut Tx) {
    let Err(error) = answer else { return };
    s.settings = before;
    apply_theme(s, tx);
    let toast = Toast::new("Couldn't save the settings").description(error).tone(ToastTone::Error);
    s.toasts.show(toast, tx.clock());
}

// ── Public API ────────────────────────────
/// Makes the system's own parts of the window (its title bar, its menus) light or dark too.
pub fn apply_theme(s: &App, tx: &mut Tx) {
    tx.set_color_scheme(match s.settings.look.theme {
        Theme::System => ColorScheme::System,
        Theme::Light => ColorScheme::Light,
        Theme::Dark => ColorScheme::Dark,
    });
}

/// Changes how the window looks.
pub fn set_look(s: &mut App, look: Look, tx: &mut Tx) {
    let before = s.settings.clone();
    s.settings.look = look.clone();
    apply_theme(s, tx);
    s.jobs.run(
        "save look",
        move |config| settings::set_look(&config, look),
        move |s, answer, tx| saved(s, answer, before, tx),
    );
}
