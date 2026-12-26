//! The window's own behavior, run without a window.

use iro_ui::rune::{Env, Runtime, TitlebarAction};

use super::*;
use crate::app::Frame;
use crate::fake;

fn window(state: App) -> Runtime<App> {
    let mut rt = Runtime::new(state, view, (1200.0, 780.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt
}

#[test]
fn settings_opens_and_a_second_click_goes_back() {
    let mut rt = window(fake::app());
    rt.click_by_role("button", "Settings");
    assert_eq!(rt.state.view, View::Settings);
    rt.frame(0.1);
    rt.click_by_role("button", "Settings");
    assert_eq!(rt.state.view, View::Projects);
    rt.frame(0.2);
    rt.click_by_role("button", "Settings");
    rt.frame(0.3);
    rt.click_by_role("button", "Workstation");
    assert_eq!(rt.state.view, View::Projects, "the name opens the projects, as a site's logo does");
}

#[test]
fn the_empty_header_moves_the_window_unless_the_system_has_its_own_title_bar() {
    for (frame, drags) in [(Frame::Custom, true), (Frame::Overlay, true), (Frame::Native, false)] {
        let mut rt = window(App { frame, ..fake::app() });
        rt.pointer_move(600.0, 24.0);
        rt.pointer_down(600.0, 24.0);
        // Some systems wait for the pointer to move first.
        rt.pointer_move(620.0, 24.0);
        assert_eq!(matches!(rt.take_titlebar_action(), Some(TitlebarAction::Drag)), drags, "{frame:?}");
    }
}

#[test]
fn a_folder_that_isnt_a_workstation_offers_to_be_set_up() {
    let mut s = fake::app();
    s.workstations.error = Some("C:/path/to/games isn't a workstation: it has no .workstation file.".into());
    s.workstations.offer_setup = Some("C:/path/to/games".into());
    let mut rt = window(s);
    rt.click_by_role("button", "Set it up as a new workstation");
    assert_eq!(rt.state.workstations.pending_setup, Some("C:/path/to/games".into()));
    rt.frame(0.1);
    rt.click_by_role("button", "Cancel");
    assert_eq!(rt.state.workstations.pending_setup, None);
}

#[test]
fn later_hides_the_update() {
    let mut s = fake::app();
    (s.update.can_update, s.update.latest) = (true, Some("9.0.0".into()));
    let mut rt = window(s);
    rt.click_by_role("button", "Later");
    assert_eq!(rt.state.update.offered(), None);
}
