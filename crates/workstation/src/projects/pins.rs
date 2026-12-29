//! Pins: the projects kept at the top of the list, in a card of their own, and in the taskbar button's menu. They're
//! saved with the app's settings, not in the project's `.workstation`, which others may share.

// ── Imports ───────────────────────────────
use workstation_core::settings;

use crate::app::App;
use crate::preferences;
use crate::system::taskbar;

// ── Private helpers ───────────────────────
/// What the open workstation's pins are saved under.
fn root(s: &App) -> Option<String> {
    s.workstations.current().map(|w| w.root.to_string_lossy().into_owned())
}

// ── Public API ────────────────────────────
/// The open workstation's pinned projects, by path.
pub fn of(s: &App) -> &[String] {
    root(s).and_then(|root| s.settings.pins.get(&root)).map_or(&[], Vec::as_slice)
}

/// Pins a project, or takes its pin off.
pub fn toggle(s: &mut App, path: &str) {
    let Some(root) = root(s) else { return };
    let mut pins = of(s).to_vec();
    let before = pins.len();
    pins.retain(|pin| pin != path);
    if pins.len() == before {
        pins.push(path.to_string());
    }
    super::glide(s, |s| _ = s.settings.pins.insert(root.clone(), pins.clone()));
    show_in_taskbar(s);
    preferences::save(s, Some("Couldn't save the pinned projects"), move |config| {
        settings::set_pins(config, &root, pins)
    });
}

/// The pinned projects that are still there, each a name and its path.
pub fn named(s: &App) -> impl Iterator<Item = (&str, &str)> {
    of(s).iter().filter_map(|path| s.projects.find(path)).map(|p| (p.name.as_str(), p.path.as_str()))
}

/// Puts the pinned projects in the taskbar button's menu.
pub fn show_in_taskbar(s: &App) {
    taskbar::show(named(s));
}
