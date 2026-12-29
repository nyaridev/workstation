//! Settings and the side panels, run without a window.

use iro_ui::rune::{Env, Key, KeyEvent, Mods, Runtime};
use workstation_core::settings::Theme;

use crate::app::{App, View, poll};
use crate::fake;
use crate::shell::view;

fn window(state: App) -> Runtime<App> {
    let mut rt = Runtime::new(state, view, (1200.0, 780.0), Env::new(false, 1.0));
    rt.poll = Some(poll);
    rt.frame(0.0);
    rt
}

fn in_settings() -> Runtime<App> {
    let mut s = fake::app();
    s.view = View::Settings;
    window(s)
}

#[test]
fn a_switch_and_the_theme_change_the_settings_at_once() {
    let mut rt = in_settings();
    assert!(rt.state.settings.preferences.close_to_tray);
    rt.click(if cfg!(target_os = "macos") { "Close to the menu bar" } else { "Close to tray" });
    rt.frame(0.1);
    assert!(!rt.state.settings.preferences.close_to_tray);
    rt.click_by_role("radio", "Dark");
    rt.frame(0.2);
    assert_eq!(rt.state.settings.look.theme, Theme::Dark);
    assert_eq!(rt.state.painted, Some(Theme::Dark));
}

#[test]
fn removing_a_workstation_asks_first() {
    let mut rt = in_settings();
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
    let drawn = rt.stats.rebuilds;
    rt.pointer_down(x, y);
    for step in 1..=6 {
        rt.pointer_move(x - 10.0 * step as f32, y);
        rt.frame(0.01 * step as f64);
    }
    assert!((rt.find("history-grip").unwrap().0 - (x - 60.0)).abs() < 1.0, "the panel follows the pointer");
    assert_eq!(rt.stats.rebuilds, drawn, "a drag moves the panel without drawing the window again");
    rt.pointer_up(x - 60.0, y);
    rt.frame(0.1);
    assert!(rt.state.resized.is_some(), "not saved while it may still move");
    rt.frame(1.0);
    assert!(rt.state.resized.is_none());
    assert_eq!(rt.state.settings.panel_widths.get("history"), Some(&620));
}

#[test]
fn a_panels_handle_shows_until_its_let_go_of() {
    let mut rt = window(fake::overview());
    let (x, y) = rt.find("history-grip").unwrap();
    let shown = |rt: &Runtime<App>| {
        let all = rt.elements();
        let grip = all.iter().find(|one| one.key.as_deref() == Some("history-grip")).unwrap().path.clone();
        let inside = all.iter().filter(|one| one.path != grip && one.path.starts_with(&grip));
        inside.map(|one| one.opacity).fold(0.0, f32::max)
    };
    assert!(shown(&rt) < 0.01, "it's out of sight at rest");
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    // Past the panel's least width and out of the window: the handle stays behind, off the pointer.
    for to in [x + 60.0, 1150.0, 1400.0, 1400.0] {
        rt.pointer_move(to, y - 30.0);
        (0..20).for_each(|_| _ = rt.frame(0.025));
        assert!(shown(&rt) > 0.99, "it's gone with the pointer at {to}: {}", shown(&rt));
    }
    rt.pointer_up(1400.0, y - 30.0);
    (0..40).for_each(|_| _ = rt.frame(0.025));
    assert!(shown(&rt) < 0.01, "it goes once it's let go of");
}

#[test]
fn many_arrow_keys_on_a_panel_leave_one_wait() {
    let mut rt = window(fake::overview());
    (0..40).for_each(|_| _ = rt.frame(0.025));
    rt.update(|_, tx| tx.focus("history-grip", true));
    rt.frame(0.01);
    for _ in 0..12 {
        rt.key(KeyEvent { key: Key::Left, mods: Mods::default() });
        rt.frame(0.03);
    }
    assert!(rt.state.resized.is_some());
    let waits = fake::waits(&mut rt);
    assert!(waits <= 2, "{waits} waits");
    assert!(rt.state.resized.is_none(), "it's saved once it has settled");
}

#[test]
fn a_double_click_glides_a_panel_back_to_its_usual_width() {
    let mut rt = window(fake::overview());
    let (usual, y) = rt.find("history-grip").unwrap();
    rt.pointer_down(usual, y);
    rt.pointer_move(usual - 100.0, y);
    rt.pointer_up(usual - 100.0, y);
    (0..20).for_each(|_| _ = rt.frame(0.1));
    let wide = rt.find("history-grip").unwrap().0;
    assert!((wide - (usual - 100.0)).abs() < 1.0);
    for _ in 0..2 {
        rt.pointer_down(wide, y);
        rt.pointer_up(wide, y);
    }
    rt.frame(0.01);
    rt.frame(0.05);
    let between = rt.find("history-grip").unwrap().0;
    assert!(between > wide + 1.0 && between < usual - 1.0, "on its way at {between}, from {wide} to {usual}");
    (0..40).for_each(|_| _ = rt.frame(0.05));
    assert!((rt.find("history-grip").unwrap().0 - usual).abs() < 1.0);
}

#[test]
fn done_milestones_fold_into_one_line() {
    let mut s = fake::app();
    crate::milestones::open(&mut s, "games/godot/swamp/".into(), Some("Server".into()));
    let mut rt = window(s);
    let at = |rt: &Runtime<App>, i: usize| rt.find(&format!("Server-{i}"));
    assert!(at(&rt, 0).is_none() && at(&rt, 1).is_none(), "the done ones are out of the way");
    assert!(at(&rt, 2).is_some() && at(&rt, 3).is_some());
    rt.click_by_role("button", "2 done milestones");
    (0..20).for_each(|_| _ = rt.frame(0.05));
    assert!(at(&rt, 0).unwrap().1 < at(&rt, 2).unwrap().1);
}
