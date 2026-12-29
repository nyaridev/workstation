//! App: how the window looks, and what starting the system and closing the window do.

// ── Imports ───────────────────────────────
use iro_ui::rune::El;
use iro_ui::style::Look;
use iro_ui::{Segmented, SegmentedOption, SegmentedSize, icons};
use workstation_core::settings::{Look as Saved, Preferences, Theme};

use super::rows::{card, setting};
use crate::app::App;
use crate::preferences::{set_look, set_preferences};
use crate::theme::unhovered;

// ── Constants ─────────────────────────────
const THEMES: [(&str, &str, Theme); 3] =
    [("system", "System", Theme::System), ("light", "Light", Theme::Light), ("dark", "Dark", Theme::Dark)];

// ── Private helpers ───────────────────────
fn look_switch(look: &Look, label: &str, hint: &str, on: bool, flip: fn(&mut Saved)) -> El {
    super::rows::switch(look, false, label, hint, on, move |s: &mut App| {
        let mut changed = s.settings.look.clone();
        flip(&mut changed);
        set_look(s, changed);
    })
}

/// A switch of the preferences.
pub fn preference(look: &Look, first: bool, (label, hint): (&str, &str), on: bool, flip: fn(&mut Preferences)) -> El {
    super::rows::switch(look, first, label, hint, on, move |s: &mut App| {
        let mut changed = s.settings.preferences.clone();
        flip(&mut changed);
        set_preferences(s, changed);
    })
}

// ── Public API ────────────────────────────
/// The Look section.
pub fn look(s: &App, look: &Look) -> El {
    let saved = &s.settings.look;
    let now = THEMES.iter().find(|(_, _, theme)| *theme == saved.theme).map_or("system", |(value, _, _)| value);
    let theme = setting(true, "Theme", |c| {
        let options = THEMES.map(|(value, label, _)| SegmentedOption::new(value, label));
        let pick = |s: &mut App, picked: &str| {
            if let Some((_, _, theme)) = THEMES.iter().find(|(value, _, _)| *value == picked) {
                let changed = Saved { theme: *theme, ..s.settings.look.clone() };
                set_look(s, changed);
            }
        };
        let switch = Segmented::new("theme", &options, now).size(SegmentedSize::Sm).label("Theme").on_pick(pick);
        let mut switch = switch.build(c);
        // Its tray, around the options.
        if let Some(tray) = switch.children.pop() {
            switch.children.push(unhovered(tray));
        }
        switch
    });
    let hint = "Applies after a restart.";
    let frame =
        look_switch(look, "Use the system title bar", hint, saved.native_frame, |l| l.native_frame = !l.native_frame);
    let hint = "Each project's size, behind its row.";
    let bars = look_switch(look, "Size bars in the list", hint, saved.size_bars, |l| l.size_bars = !l.size_bars);
    let rows = vec![theme.build(look), bars, frame];
    card(look, &icons::PALETTE, "Look", [], rows)
}

/// The Starting and closing section.
pub fn starting(s: &App, look: &Look) -> El {
    let now = &s.settings.preferences;
    let mac = cfg!(target_os = "macos");
    let tray = if mac { "menu bar" } else { "tray" };
    let start = if cfg!(windows) { "Start with Windows" } else { "Open at login" };
    let opens = if now.close_to_tray { format!("Opens in the {tray}.") } else { "Opens minimized.".into() };
    let close = if mac { "Close to the menu bar" } else { "Close to tray" };
    let keeps = format!("Closing the window keeps Workstation running. Quit from the {tray} icon's menu.");
    let rows = vec![
        preference(look, true, (start, &opens), now.start_with_system, |p| p.start_with_system = !p.start_with_system),
        preference(look, false, (close, &keeps), now.close_to_tray, |p| p.close_to_tray = !p.close_to_tray),
    ];
    card(look, &icons::APP_WINDOW, "Starting and closing", [], rows)
}
