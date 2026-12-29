//! Tests of the Cleanup page in a window without a screen, on made-up data.

use iro_ui::rune::{Env, Key, KeyEvent, Mods, Runtime, TextEdit};
use workstation_core::settings::Own;

use super::{removed, searched};
use crate::app::App;
use crate::fake;

fn window() -> Runtime<App> {
    let mut rt = Runtime::new(fake::cleanup(), crate::shell::view, (1200.0, 1400.0), Env::new(false, 1.0));
    rt.poll = Some(crate::app::poll);
    settle(&mut rt, 0.0);
    rt
}

fn settle(rt: &mut Runtime<App>, from: f64) {
    (0..40).for_each(|i| _ = rt.frame(from + f64::from(i) / 20.0));
}

#[test]
fn nothing_is_ticked_at_first_and_a_cards_tick_leaves_out_what_needs_a_look() {
    let mut rt = window();
    assert!(rt.state.cleanup.picked.is_empty());
    rt.click("all-worktrees");
    settle(&mut rt, 3.0);
    let picked = &rt.state.cleanup.picked;
    assert!(!picked.is_empty());
    let risky = rt.state.cleanup.items().iter().filter(|item| item.warning.is_some());
    assert!(risky.clone().count() > 0 && risky.clone().all(|item| !picked.contains(&item.path)));
    rt.click("all-worktrees");
    assert!(rt.state.cleanup.picked.is_empty());
}

#[test]
fn a_line_ticks_what_it_shows_and_only_a_yes_moves_it() {
    let mut rt = window();
    rt.click("pick-frameworks/kit/_dump/");
    settle(&mut rt, 3.0);
    assert_eq!(rt.state.cleanup.ticked().count(), 1);
    rt.click("cleanup-remove");
    settle(&mut rt, 6.0);
    assert!(rt.state.cleanup.asking && !rt.state.cleanup.removing);
    rt.click("cleanup-cancel");
    settle(&mut rt, 9.0);
    assert!(!rt.state.cleanup.asking && !rt.state.cleanup.removing);
    assert_eq!(rt.state.cleanup.ticked().count(), 1);
}

#[test]
fn the_search_goes_by_project_path_and_kind_and_a_cards_tick_takes_only_what_shows() {
    let mut rt = window();
    let there = |rt: &Runtime<App>, path: &str| rt.find(&format!("pick-{path}")).is_some();
    let (dump, target) = ("frameworks/kit/_dump/", "tools/rename/target/");
    for (i, (query, dumps, targets)) in
        [("KIT dump", true, false), ("rust", false, true), ("nope", false, false)].into_iter().enumerate()
    {
        rt.update(|s, _| s.cleanup.look_for(query));
        let from = (i + 1) as f64 * 10.0;
        settle(&mut rt, from);
        assert_eq!((there(&rt, dump), there(&rt, target)), (dumps, targets), "{query}");
    }
    rt.update(|s, _| s.cleanup.look_for("rename"));
    settle(&mut rt, 90.0);
    rt.click("all-rust");
    assert!(rt.state.cleanup.ticked().all(|item| item.path == target));
    assert_eq!(rt.state.cleanup.ticked().count(), 1);
}

#[test]
fn leaving_the_name_empty_is_no_mistake() {
    let mut rt = window();
    rt.click("cleanup-edit");
    settle(&mut rt, 3.0);
    rt.click("cleanup-name");
    rt.click("cleanup-beside");
    rt.click("cleanup-add");
    assert_eq!(rt.state.cleanup.refusal(), None);
    rt.update(|s, _| s.cleanup.name = TextEdit::new("*"));
    rt.click("cleanup-name");
    rt.click("cleanup-beside");
    assert_eq!(rt.state.cleanup.refusal(), None, "it's only judged once it's added");
    rt.click("cleanup-add");
    assert!(rt.state.cleanup.refusal().is_some());
    rt.update(|s, _| s.cleanup.name = TextEdit::new(""));
    assert_eq!(rt.state.cleanup.refusal(), None);
}

#[test]
fn a_crash_leaves_nothing_searching_or_moving() {
    let mut rt = window();
    rt.update(|s, tx| {
        (s.cleanup.found, s.cleanup.searching) = (None, Some(0.5));
        searched(s, Err("It crashed.".into()), tx);
    });
    settle(&mut rt, 3.0);
    assert!(rt.state.cleanup.searching.is_none());
    rt.click("cleanup-retry");
    assert!(rt.state.cleanup.searching.is_some());
    rt.update(|s, tx| {
        (s.cleanup.asking, s.cleanup.removing) = (true, true);
        removed(s, Err("It crashed.".into()), tx);
    });
    let state = &rt.state.cleanup;
    assert!(!state.asking && !state.removing && state.searching.is_some(), "it looks at what's left");
}

#[test]
fn enter_in_either_field_adds_the_name_once() {
    for field in ["cleanup-name", "cleanup-beside"] {
        let mut rt = window();
        rt.click("cleanup-edit");
        settle(&mut rt, 3.0);
        rt.update(|s, _| s.cleanup.name = TextEdit::new("*.bak"));
        rt.click(field);
        rt.click(if field == "cleanup-name" { "cleanup-beside" } else { "cleanup-name" });
        assert!(rt.state.settings.cleanup.own.is_empty(), "leaving {field} adds nothing");
        rt.click(field);
        for key in [Key::Enter, Key::Enter, Key::Text("b".into())] {
            rt.key(KeyEvent { key, mods: Mods::default() });
            rt.frame(0.1);
        }
        assert!(rt.state.cleanup.editing && rt.state.cleanup.name.text == "b", "the next one can be typed at once");
        assert_eq!(rt.state.settings.cleanup.own, [Own { name: "*.bak".into(), beside: String::new() }], "{field}");
        assert_eq!(rt.state.cleanup.refusal(), None);
    }
}

#[test]
fn a_name_is_added_once_and_taken_off_again() {
    let mut rt = window();
    rt.click("cleanup-edit");
    settle(&mut rt, 3.0);
    let add = |rt: &mut Runtime<App>, name: &str| {
        rt.update(|s, _| s.cleanup.name = TextEdit::new(name));
        rt.click("cleanup-add");
    };
    add(&mut rt, "*");
    assert!(rt.state.cleanup.refusal().is_some() && rt.state.settings.cleanup.own.is_empty());
    add(&mut rt, "*.bak");
    add(&mut rt, "*.bak");
    assert_eq!(rt.state.settings.cleanup.own, [Own { name: "*.bak".into(), beside: String::new() }]);
    settle(&mut rt, 6.0);
    rt.click("off-own/*.bak/");
    assert!(rt.state.settings.cleanup.own.is_empty());
    rt.click("rule-Rust builds");
    assert_eq!(rt.state.settings.cleanup.switched.get("rust"), Some(&false));
}
