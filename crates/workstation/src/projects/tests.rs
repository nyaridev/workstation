//! The list's behavior, run without a window.

use iro_ui::rune::{Env, Key, KeyEvent, Mods, Runtime};

use super::*;
use crate::fake;
use crate::shell::view;

fn window(state: App) -> Runtime<App> {
    let mut rt = Runtime::new(state, view, (1200.0, 780.0), Env::new(false, 1.0));
    rt.poll = Some(crate::app::poll);
    rt.frame(0.0);
    rt
}

#[test]
fn a_kind_chip_shows_only_its_projects() {
    let mut rt = window(fake::app());
    assert!(rt.find("tools/rename/").is_some());
    rt.click("kind-Games");
    rt.frame(5.0);
    assert_eq!(rt.state.projects.filters.group, "Games");
    assert!(rt.find("tools/rename/").is_none());
    assert!(rt.find("games/godot/swamp/").is_some());
}

#[test]
fn a_home_opens_to_its_folders_and_folds_shut_again() {
    let mut rt = window(fake::app());
    let game = "games/godot/swamp/game/-line";
    assert!(rt.find(game).is_none());
    rt.click("games/godot/swamp/-line");
    let step = |rt: &mut Runtime<App>, from: u32| (from..from + 60).for_each(|i| _ = rt.frame(f64::from(i) / 20.0));
    step(&mut rt, 1);
    assert!(rt.find(game).is_some());
    assert!(rt.state.projects.folds.is_empty(), "the ink has settled");
    rt.click("games/godot/swamp/-line");
    step(&mut rt, 61);
    assert!(rt.find(game).is_none());
}

#[test]
fn a_window_at_rest_stops_drawing() {
    let mut s = fake::app();
    s.settings.look.liquid_background = false;
    let mut rt = window(s);
    (1..40).for_each(|_| _ = rt.frame(0.1));
    assert!(!rt.animating(), "something still moves");
    assert_eq!(rt.next_wake(), None, "something still asks for a frame");
}

#[test]
fn a_missing_file_opens_its_form_prefilled() {
    let mut rt = window(fake::app());
    rt.click_by_role("button", "Add .workstation…");
    rt.frame(0.1);
    let form = rt.state.projects.register.as_ref().unwrap();
    assert!(form.is_for("tools/rename/"));
    assert!(rt.find("register-save").is_some());
}

#[test]
fn the_tag_dialog_adds_what_is_typed_as_a_tag() {
    let mut s = fake::app();
    tag_dialog::open(&mut s, "games/godot/swamp/");
    let mut rt = window(s);
    rt.frame(0.1);
    for c in "Boss Fight".chars() {
        rt.key(KeyEvent { key: Key::Text(c.to_string()), mods: Mods::default() });
    }
    rt.frame(0.2);
    rt.click("add-tag");
    rt.frame(0.3);
    rt.click("tag-godot");
    rt.frame(0.4);
    assert_eq!(rt.state.projects.tag_dialog.as_ref().unwrap().tags(), ["co-op", "survival", "boss-fight"]);
}
