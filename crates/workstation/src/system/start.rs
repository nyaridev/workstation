//! Start: opening Workstation, minimized, when the user signs in. The preference wins: saving it turns the system's entry
//! on or off, and an installed build puts back an entry an upgrade removed. A development run leaves the system alone, so
//! the entry never points at it.

// ── Imports ───────────────────────────────
use std::path::Path;

use iro_ui::rune::login_item::{LoginItemOptions, LoginItemStatus, set_enabled_with};
use workstation_core::settings::{self, Preferences};
use workstation_core::start::{MINIMIZED, plan, take_installer_choice};

use crate::config::INSTALLED;

// ── Constants ─────────────────────────────
/// The entry's name. On Windows every version used this one, so an upgrade replaces the entry instead of doubling it.
const ENTRY: &str = match option_env!("WORKSTATION_TEST_ID") {
    Some(id) => id,
    None if cfg!(windows) => "Workstation",
    None => "workstation",
};
const WHAT: &str = if cfg!(windows) { "start with Windows" } else { "open at login" };

// ── Public API ────────────────────────────
/// Whether the system started this run at sign-in.
// shortcut: a macOS login item takes no arguments, so there the window opens normally at sign-in; a bundled LaunchAgent
// with the argument in its plist would start it hidden.
pub fn at_sign_in() -> bool {
    std::env::args().any(|arg| arg == MINIMIZED)
}

/// Makes the system's start entry match `on`.
pub fn sync(on: bool) -> Result<(), String> {
    if !INSTALLED {
        return Ok(());
    }
    let entry = LoginItemOptions::new().app_id(ENTRY).display_name("Workstation").arg(MINIMIZED);
    match set_enabled_with(on, &entry) {
        // Turned off in the system's own settings, which only the user can take back.
        Ok(LoginItemStatus::RequiresApproval) if on => {
            Err(format!("Couldn't change {WHAT}: it's turned off for Workstation in the system's startup apps."))
        }
        Ok(_) => Ok(()),
        Err(error) => Err(format!("Couldn't change {WHAT}: {error}")),
    }
}

/// At start: takes the installer's choice into the preference when there is one, and makes the entry match; otherwise
/// puts back an entry the preference wants. Gives the preferences back when the installer changed them.
pub fn restore(config: &Path) -> Option<Preferences> {
    if !INSTALLED {
        return None;
    }
    let preferences = settings::load(config).preferences;
    let plan = plan(preferences.start_with_system, take_installer_choice(config));
    // The app works without its start entry; Settings shows the error when the user changes it.
    if plan.sync {
        let _ = sync(plan.on);
    }
    let changed = Preferences { start_with_system: plan.on, ..preferences };
    plan.save.then(|| settings::set_preferences(config, changed).ok()).flatten().map(|saved| saved.preferences)
}
