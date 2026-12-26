//! Settings: the page in tabs, each section a card: Workstations (the saved ones, opening, adding, setting up and removing
//! them) and App (the look, starting and closing, and About: the build and its updates).

mod about;
mod app_tab;
mod rows;
mod workstations;

// ── Imports ───────────────────────────────
use std::path::PathBuf;
use std::rc::Rc;

use iro_ui::rune::{El, ScrollSpec, col, row};
use iro_ui::style::Look;
use iro_ui::{Computed, Tab, Tabs, icons};

use crate::app::App;
use crate::theme::px;

pub use workstations::dialogs;

// ── State ─────────────────────────────────
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Workstations,
    App,
}

#[derive(Default)]
pub struct State {
    pub page: Page,
    /// The workstation waiting for a yes before it leaves the list.
    pub removing: Option<PathBuf>,
}

// ── Public API ────────────────────────────
pub fn view(s: &App, look: &Look, layer: &mut Vec<El>) -> El {
    let page = s.settings_page.page;
    let tabs =
        [Tab::new("workstations", "Workstations").icon(&icons::FOLDERS), Tab::new("app", "App").icon(&icons::INFO)];
    let gap = px(look, "--iro-space-4");
    let sections = |_: &Rc<Computed>| {
        let cards = match page {
            Page::Workstations => vec![workstations::section(s, look)],
            Page::App => vec![app_tab::look(s, look), app_tab::starting(s, look), about::section(s, look)],
        };
        // The tabs leave some room over their panel already.
        col().w_full().pt(gap - px(look, "--iro-space-3")).gap(gap).children(cards)
    };
    let pick = |s: &mut App, picked: &str| {
        s.settings_page.page = if picked == "app" { Page::App } else { Page::Workstations };
    };
    let now = if page == Page::App { "app" } else { "workstations" };
    let tabs = Tabs::new("settings", &tabs, now).label("Settings").on_pick(pick).panel(sections);
    let column = col().max_w(px(look, "--iro-space-6") * 26.0).grow(1.0).flex_basis(0.0);
    let middle = row().w_full().justify_center().px(gap).pt(gap).pb(gap);
    let middle = middle.child(column.child(tabs.build(look, layer).w_full()));
    col().w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec::default()).key("settings-page").child(middle)
}

#[cfg(test)]
mod tests;
