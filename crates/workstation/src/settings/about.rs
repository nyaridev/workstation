//! About: which build is running and on which system, and its own updates from GitHub: where they stand, Check now, Update
//! and restart, and whether it checks by itself.

// ── Imports ───────────────────────────────
use iro_ui::rune::{El, col, row};
use iro_ui::style::Look;
use iro_ui::{Button, ProgressBar, Size, icons};

use super::app_tab::preference;
use super::rows::{card, setting};
use crate::app::App;
use crate::theme::{px, words};
use crate::update::{self, Step};
use crate::when;

// ── Constants ─────────────────────────────
const SYSTEM: &str = if cfg!(windows) {
    "Windows"
} else if cfg!(target_os = "macos") {
    "macOS"
} else {
    "Linux"
};

// ── Public API ────────────────────────────
/// The About section.
pub fn section(s: &App, look: &Look) -> El {
    let state = &s.update;
    let name = format!("Workstation {} for {SYSTEM}", state.current);
    let gap = px(look, "--iro-space-2");
    let buttons = |c: &std::rc::Rc<iro_ui::Computed>| {
        if !state.can_update {
            return row();
        }
        let check = Button::new("Check now")
            .key("check-update")
            .size(Size::Sm)
            .icon(&icons::REFRESH)
            .loading(state.step == Some(Step::Checking))
            .disabled(state.step.is_some())
            .on_press(update::check);
        let install =
            state.latest.is_some().then(|| update::install_button(state).icon(&icons::ARROW_UP_CIRCLE).build(c));
        row().gap(gap).child(check.build(c)).children(install)
    };
    let line = |_: &std::rc::Rc<iro_ui::Computed>| {
        let tone = if state.error.is_some() && state.step.is_none() { "--iro-danger" } else { "--iro-fg-3" };
        let line = words(look, state.standing(when::now()), "--iro-text-xs", tone).wrap().selectable(true);
        let bar = match state.step {
            Some(Step::Downloading(done)) => Some(
                ProgressBar::new(done).label("Downloading the update").build(look).w(px(look, "--iro-space-6") * 10.0),
            ),
            _ => None,
        };
        col().gap(gap).child(line).children(bar)
    };
    let about = setting(true, &name, buttons).description_more(line).build(look);
    let words = ("Check for updates", "At start and every 6 hours.");
    let checks = preference(look, false, words, s.settings.preferences.check_for_updates, |p| {
        p.check_for_updates = !p.check_for_updates;
    });
    card(look, &icons::INFO, "About", [], vec![about, checks])
}
