//! The window's own behavior, run without a window.

use iro_ui::rune::{Env, Key, KeyEvent, Mods, Runtime, TitlebarAction};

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
}

#[test]
fn the_name_is_nothing_to_press_and_moves_the_window() {
    let mut rt = window(fake::app());
    rt.click_by_role("button", "Settings");
    rt.frame(0.1);
    let [x, y, w, h] = rect(&rt, "brand");
    let at = (x + w / 2.0, y + h / 2.0);
    rt.pointer_move(at.0, at.1);
    rt.pointer_down(at.0, at.1);
    rt.pointer_up(at.0, at.1);
    rt.frame(0.1);
    assert_eq!(rt.state.view, View::Settings);
    assert!(rt.find_by_role("button", "Workstation").is_err());
    // Long enough after the click not to be its second one, which maximizes.
    rt.frame(1.0);
    assert!(drags(&mut rt, at));
}

#[test]
fn disk_space_opens_from_the_header_and_closes() {
    let mut rt = window(fake::sized());
    rt.state.sizes.open = false;
    rt.click_by_role("button", "Disk space");
    rt.frame(0.1);
    assert!(rt.state.sizes.open);
    rt.click_by_role("button", "Close Disk space");
    assert!(!rt.state.sizes.open);
}

fn rect(rt: &Runtime<App>, key: &str) -> [f32; 4] {
    rt.elements().into_iter().find(|e| e.key.as_deref() == Some(key)).unwrap_or_else(|| panic!("no {key}")).rect
}

// The middle of a page's tab.
fn tab(rt: &Runtime<App>, page: &str) -> (f32, f32) {
    let [x, y, w, h] = rect(rt, &format!("pages-{page}"));
    (x + w / 2.0, y + h / 2.0)
}

// Whether a drag from a point of the header moves the window.
fn drags(rt: &mut Runtime<App>, (x, y): (f32, f32)) -> bool {
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    // Some systems wait for the pointer to move first.
    rt.pointer_move(x + 20.0, y);
    let drags = matches!(rt.take_titlebar_action(), Some(TitlebarAction::Drag));
    rt.pointer_up(x + 20.0, y);
    drags
}

#[test]
fn the_pages_are_in_the_windows_middle_with_room_on_both_sides() {
    for frame in [Frame::Custom, Frame::Overlay, Frame::Native] {
        for (width, scale) in [(820.0, 1.0), (1200.0, 1.0), (1201.0, 1.25), (2560.0, 1.5)] {
            let mut rt = window(App { frame, ..fake::app() });
            rt.set_viewport((width, 780.0), scale);
            rt.frame(0.1);
            let [x, _, w, _] = rect(&rt, "pages-scroller");
            assert!((x + w / 2.0 - width / 2.0).abs() <= 1.0, "{frame:?} at {width}: {x} and {w} wide");
            let [brand, _, name, _] = rect(&rt, "brand");
            assert!(brand + name + 16.0 <= x && x + w + 16.0 <= rect(&rt, "sizes")[0], "{frame:?} at {width}");
            let [first, last] = ["projects", "cleanup"].map(|page| rect(&rt, &format!("pages-{page}")));
            assert!(first[0] >= x - 0.5 && last[0] + last[2] <= x + w + 0.5, "cut off: {frame:?} at {width}");
        }
    }
}

#[test]
fn the_empty_header_moves_the_window_unless_the_system_has_its_own_title_bar() {
    for (frame, moves) in [(Frame::Custom, true), (Frame::Overlay, true), (Frame::Native, false)] {
        let mut rt = window(App { frame, ..fake::app() });
        let [x, _, w, _] = rect(&rt, "pages-scroller");
        // Far from the pages, and right beside them.
        for at in [300.0, x - 4.0, x + w + 4.0, 900.0] {
            assert_eq!(drags(&mut rt, (at, 24.0)), moves, "{frame:?} at {at}");
        }
    }
}

#[test]
fn a_drag_on_a_page_moves_neither_the_pages_nor_the_window() {
    for scale in [1.0, 1.25, 1.5] {
        let mut rt = window(fake::app());
        rt.set_viewport((1200.0, 780.0), scale);
        rt.frame(0.1);
        let before = rect(&rt, "pages-projects");
        let (x, y) = tab(&rt, "projects");
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        for step in 1..=10_u8 {
            rt.pointer_move(x - 5.0 * f32::from(step), y);
            rt.frame(0.01);
            assert_eq!(rect(&rt, "pages-projects"), before, "at {scale}");
        }
        assert_eq!(rt.take_titlebar_action(), None);
        rt.pointer_up(x - 50.0, y);
        rt.wheel(x, y, -200.0);
        rt.frame(0.1);
        assert_eq!(rect(&rt, "pages-projects"), before, "at {scale}");
    }
}

// Whether a screen reader hears that a page's tab is the picked one.
fn picked(rt: &Runtime<App>, page: &str) -> bool {
    let said = rt.accessibility_json().to_string();
    let (_, tab) = said.split_once(&format!("\"key\":\"pages-{page}\"")).unwrap_or_else(|| panic!("no {page}"));
    let states = tab.split_once("\"states\":[").and_then(|(_, rest)| rest.split_once(']')).expect("its states").0;
    states.split(',').any(|state| state == "\"selected\"")
}

#[test]
fn the_pages_switch_by_a_click_the_keyboard_and_the_menu_and_the_mark_glides_there() {
    let mut rt = window(fake::app());
    let press = |rt: &mut Runtime<App>, key: Key| rt.key(KeyEvent { key, mods: Mods::default() });
    let arrives = |rt: &mut Runtime<App>, page: &str, view: View| {
        // The picked tab holds the mark, which flies there from the last one.
        let glides = (0..10).any(|_| {
            rt.frame(0.02);
            rt.elements().iter().any(|e| e.flying && e.path.contains(&format!("/pages-{page}/")))
        });
        assert!(glides, "the mark jumps to {page}");
        (0..60).for_each(|_| _ = rt.frame(0.02));
        assert_eq!(rt.state.view, view);
        assert_eq!(["projects", "cleanup"].map(|tab| picked(rt, tab)), ["projects", "cleanup"].map(|tab| tab == page));
    };
    rt.click_by_role("tab", "Cleanup");
    arrives(&mut rt, "cleanup", View::Cleanup);

    rt.focus_by_role("button", "Disk space");
    rt.frame(0.1);
    rt.key(KeyEvent { key: Key::Tab, mods: Mods { shift: true, ..Mods::default() } });
    rt.frame(0.1);
    assert!(rt.find_by_role("tab", "Cleanup").unwrap().focused, "Tab goes to the picked page");
    press(&mut rt, Key::Left);
    arrives(&mut rt, "projects", View::Projects);

    rt.secondary_down(400.0, 24.0);
    rt.secondary_up(400.0, 24.0);
    (0..30).for_each(|_| _ = rt.frame(0.02));
    // Frames pass between the pointer's move and the click, as in the real window: in one frame the mark would jump.
    let [x, y, w, h] = rt.find_by_role("menuitem", "Cleanup").unwrap().rect;
    rt.pointer_move(x + w / 2.0, y + h / 2.0);
    rt.frame(0.02);
    rt.pointer_down(x + w / 2.0, y + h / 2.0);
    rt.frame(0.02);
    rt.pointer_up(x + w / 2.0, y + h / 2.0);
    arrives(&mut rt, "cleanup", View::Cleanup);
}

#[test]
fn no_page_is_picked_in_settings() {
    let mut rt = window(App { view: View::Settings, ..fake::app() });
    assert_eq!(["projects", "cleanup"].map(|page| picked(&rt, page)), [false, false]);
    rt.click_by_role("tab", "Cleanup");
    rt.frame(0.1);
    assert!(rt.state.view == View::Cleanup && picked(&rt, "cleanup"));
}

#[test]
fn there_are_no_pages_before_a_workstation_is_added() {
    let rt = window(fake::empty());
    assert!(rt.find_all_by_role("tab", "Projects").is_empty());
}

#[test]
fn a_right_click_on_the_header_opens_the_apps_own_menu() {
    let mut rt = window(fake::app());
    let open = |rt: &mut Runtime<App>| {
        rt.secondary_down(400.0, 24.0);
        rt.secondary_up(400.0, 24.0);
        rt.frame(0.1);
    };
    open(&mut rt);
    assert_eq!(rt.state.window_menu, Some((400.0, 24.0)));
    assert_eq!(rt.take_window_menu(), None, "the system's menu stays away");
    rt.click_by_role("menuitem", "Settings");
    rt.frame(0.1);
    assert_eq!((rt.state.view, rt.state.window_menu), (View::Settings, None));
    open(&mut rt);
    rt.click_by_role("menuitem", "Minimize");
    assert!(rt.state.window_act.is_some());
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
fn a_resize_draws_the_view_again_only_under_something_open() {
    let mut rt = window(fake::app());
    let resize = |rt: &mut Runtime<App>, width: f32| {
        let before = rt.stats.rebuilds;
        rt.set_viewport((width, 700.0), 1.0);
        rt.frame(0.01);
        let after = rt.stats.rebuilds;
        // While something fades out Rune draws the view at every step.
        (0..40).for_each(|i| _ = rt.frame(f64::from(i) / 40.0));
        after - before
    };
    // The first one after the window opened draws it once more.
    resize(&mut rt, 1150.0);
    assert_eq!(resize(&mut rt, 1100.0), 0);
    assert_eq!(resize(&mut rt, 1000.0), 0);
    assert_eq!(resize(&mut rt, 900.0), 0, "the columns glide without it");
    assert_eq!(resize(&mut rt, 880.0), 0);
    // A panel is as wide as the window lets it.
    rt.update(|s, _| s.workstations.pending_setup = Some("C:/path/to/games".into()));
    rt.frame(0.1);
    assert!(resize(&mut rt, 860.0) > 0);
}

#[test]
fn a_long_resize_leaves_no_more_waits_than_a_short_one() {
    let mut rt = window(fake::app());
    (0..40).for_each(|_| _ = rt.frame(0.025));
    for step in 0..30_u8 {
        rt.set_viewport((1190.0 - f32::from(step), 700.0), 1.0);
        rt.frame(0.003);
    }
    // The last step's, and one for the layout that follows it.
    let waits = fake::waits(&mut rt);
    assert!(waits <= 2, "{waits} waits");
}

#[test]
fn later_hides_the_update() {
    let mut s = fake::app();
    (s.update.can_update, s.update.latest) = (true, Some("9.0.0".into()));
    let mut rt = window(s);
    rt.click_by_role("button", "Later");
    assert_eq!(rt.state.update.offered(), None);
}
