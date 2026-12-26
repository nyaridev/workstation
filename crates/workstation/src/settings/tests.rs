//! Settings and the side panels, run without a window.

use iro_ui::rune::{Env, Runtime};
use workstation_core::settings::Theme;

use super::Page;
use crate::app::{App, View, poll};
use crate::fake;
use crate::shell::view;

fn window(state: App) -> Runtime<App> {
    let mut rt = Runtime::new(state, view, (1200.0, 780.0), Env::new(false, 1.0));
    rt.poll = Some(poll);
    rt.frame(0.0);
    rt
}

fn in_settings(page: Page) -> Runtime<App> {
    let mut s = fake::app();
    (s.view, s.settings_page.page) = (View::Settings, page);
    window(s)
}

#[test]
fn a_switch_and_the_theme_change_the_settings_at_once() {
    let mut rt = in_settings(Page::App);
    assert!(rt.state.settings.preferences.close_to_tray);
    rt.click("Close to tray");
    rt.frame(0.1);
    assert!(!rt.state.settings.preferences.close_to_tray);
    rt.click_by_role("radio", "Dark");
    rt.frame(0.2);
    assert_eq!(rt.state.settings.look.theme, Theme::Dark);
    assert_eq!(rt.state.painted, Some(Theme::Dark));
}

#[test]
fn removing_a_workstation_asks_first() {
    let mut rt = in_settings(Page::Workstations);
    rt.click("remove-D:/work");
    rt.frame(0.1);
    assert_eq!(rt.state.settings_page.removing, Some("D:/work".into()));
    rt.click("remove-cancel");
    rt.frame(0.2);
    assert_eq!(rt.state.settings_page.removing, None);
}

#[test]
fn a_repos_row_opens_its_overview_and_a_file_its_diff() {
    let mut rt = window(fake::app());
    rt.click("games/roblox/fish-dive/-line");
    rt.frame(0.1);
    assert!(rt.state.history.is_some());
    rt.frame(1.0);
    assert!(rt.state.history.as_ref().unwrap().late, "it stops waiting for a slow repo");

    let mut s = fake::overview();
    s.history.as_mut().unwrap().open.clear();
    let mut rt = window(s);
    assert!(rt.find("diff-src/app/App.tsx").is_none());
    rt.click_by_role("button", "modified src/app/App.tsx");
    rt.frame(0.1);
    assert!(rt.find("diff-src/app/App.tsx").is_some());
}

#[test]
fn a_dragged_panel_keeps_its_width() {
    let mut rt = window(fake::overview());
    let (x, y) = rt.find("history-grip").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_move(x - 60.0, y);
    rt.pointer_up(x - 60.0, y);
    rt.frame(0.1);
    assert_eq!(rt.state.settings.panel_widths.get("history"), Some(&620));
    assert!(rt.state.resized.is_some(), "not saved while it may still move");
    rt.frame(1.0);
    assert!(rt.state.resized.is_none());
}
