//! Settings: one page of cards: Workstations (the saved ones, opening, adding, setting up and removing them), the look,
//! starting and closing, and About (the build and its updates).

mod about;
mod app;
pub mod rows;
mod workstations;

// ── Imports ───────────────────────────────
use std::path::PathBuf;

use iro_ui::rune::{El, ScrollSpec, col, row};
use iro_ui::style::Look;

use crate::app::App;
use crate::theme::px;

pub use workstations::dialogs;

// ── State ─────────────────────────────────
#[derive(Default)]
pub struct State {
    /// The workstation waiting for a yes before it leaves the list.
    pub removing: Option<PathBuf>,
}

// ── Public API ────────────────────────────
pub fn view(s: &App, look: &Look) -> El {
    let gap = px(look, "--iro-space-4");
    let cards = [workstations::section(s, look), app::look(s, look), app::starting(s, look), about::section(s, look)];
    let column = col().max_w(px(look, "--iro-space-6") * 26.0).grow(1.0).flex_basis(0.0).gap(gap).children(cards);
    let middle = row().w_full().justify_center().px(gap).pt(gap).pb(gap).child(column);
    col().w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec::default()).key("settings-page").child(middle)
}

#[cfg(test)]
mod tests;
