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
fn the_list_sorts_by_size_and_its_bars_turn_on_and_off() {
    let mut rt = window(fake::sized());
    let top = |rt: &Runtime<App>, path: &str| rt.find(&format!("{path}-line")).unwrap().1;
    let (small, large) = ("games/roblox/fish-dive/", "games/godot/swamp/");
    assert!(top(&rt, small) < top(&rt, large), "by name at first");
    rt.update(|s, _| set_filters(s, |filters| filters.sort = SortBy::Size));
    rt.frame(5.0);
    assert!(top(&rt, large) < top(&rt, small));
    assert!(sizes::bar(&rt.state, large) > sizes::bar(&rt.state, small), "on unless turned off");
    rt.update(|s, _| (s.sizes.open, s.view) = (false, View::Settings));
    settle(&mut rt, 9.0);
    rt.click_by_role("switch", "Size bars in the list");
    assert_eq!(sizes::bar(&rt.state, large), 0.0);
    rt.click_by_role("switch", "Size bars in the list");
    assert!(sizes::bar(&rt.state, large) > 0.0);
}

#[test]
fn edit_times_asked_for_during_a_read_are_read_once_more_after_it() {
    let mut s = fake::app();
    (s.projects.root, s.projects.filters.sort) = (Some("C:/path/to/WORKSTATION".into()), SortBy::Edited);
    refresh(&mut s);
    refresh(&mut s);
    show_edited(&mut s, Ok(HashMap::new()));
    assert!(s.projects.reading_edited, "a file saved meanwhile still counts");
    show_edited(&mut s, Ok(HashMap::from([("tools/rename/".into(), 7)])));
    assert!(!s.projects.reading_edited);
    refresh(&mut s);
    show_edited(&mut s, Err("It crashed.".into()));
    assert!(!s.projects.reading_edited && s.projects.edited["tools/rename/"] == 7);
}

#[test]
fn a_crashed_scan_or_git_read_leaves_nothing_loading() {
    let mut rt = window(fake::app());
    let count = rt.state.projects.projects().len();
    rt.update(|s, tx| scanned(s, Err("It crashed.".into()), tx));
    assert_eq!(rt.state.projects.projects().len(), count, "the list from before stays");
    rt.update(|s, tx| {
        s.projects.scan = None;
        scanned(s, Err("It crashed.".into()), tx);
    });
    rt.frame(0.1);
    assert!(rt.state.projects.scan.is_some());

    let mut s = fake::app();
    s.projects.root = Some("C:/path/to/WORKSTATION".into());
    let badges = s.projects.git.len();
    reads::all_due(&mut s);
    // With every batch crashing, each repo is still tried only once.
    for _ in 0..=count {
        reads::came(&mut s, vec!["games/godot/swamp/".into()], Err("It crashed.".into()));
    }
    assert!(!reads::came(&mut s, Vec::new(), Err("It crashed.".into())));
    assert!(badges > 0 && s.projects.git.len() == badges);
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
    rt.click("games/godot/swamp/-line");
    step(&mut rt, 61);
    assert!(rt.find(game).is_none());
}

#[test]
fn a_pinned_project_moves_to_the_top_and_back() {
    let mut rt = window(fake::app());
    let top = |rt: &Runtime<App>, path: &str| rt.find(&format!("{path}-line")).unwrap().1;
    let (home, first) = ("frameworks/kit/", "games/roblox/fish-dive/");
    assert!(top(&rt, home) > top(&rt, first));
    rt.update(|s, _| pins::toggle(s, home));
    rt.update(|s, _| s.projects.filters.group = "Frameworks".into());
    (0..30).for_each(|_| _ = rt.frame(0.05));
    assert!(rt.find("frameworks/kit/-line").is_some(), "it still counts as its own kind");
    rt.update(|s, _| s.projects.filters.group = String::new());
    (0..30).for_each(|_| _ = rt.frame(0.05));
    assert!(top(&rt, home) < top(&rt, first));
    rt.update(|s, _| pins::toggle(s, home));
    (0..30).for_each(|_| _ = rt.frame(0.05));
    assert!(top(&rt, home) > top(&rt, first));
}

#[test]
fn the_eye_hides_finished_projects_and_one_picked_in_the_taskbar_brings_them_back() {
    let mut rt = window(fake::app());
    let research = "research/2026-10-loops/";
    let there = |rt: &Runtime<App>| rt.find(&format!("{research}-line")).or(rt.find(research)).is_some();
    settle(&mut rt, 1.0);
    assert!(there(&rt));
    rt.click_by_role("button", "Hide finished projects");
    settle(&mut rt, 5.0);
    assert!(!there(&rt));
    rt.update(|s, tx| show(s, research.into(), tx));
    settle(&mut rt, 9.0);
    assert!(there(&rt) && !rt.state.projects.filters.unfinished);
}

#[test]
fn sizes_line_up_at_every_level() {
    let mut rt = window(fake::barred());
    settle(&mut rt, 1.0);
    let x = |rt: &Runtime<App>, row: &str| rt.find(&format!("{row}-size")).unwrap().0;
    let end = x(&rt, "frameworks/kit/");
    for row in ["frameworks/kit/kit-core/", "games/roblox/fish-dive/", "tools/rename/"] {
        assert_eq!(x(&rt, row), end, "{row}");
    }
}

#[test]
fn a_search_narrows_the_list_and_clearing_it_brings_the_rows_back() {
    let mut rt = window(fake::app());
    let settle = |rt: &mut Runtime<App>, from: u32| (from..from + 30).for_each(|i| _ = rt.frame(f64::from(i) / 20.0));
    rt.update(|s, _| s.projects.search = TextEdit::new("swamp"));
    settle(&mut rt, 1);
    assert!(rt.find("games/godot/swamp/").is_some());
    assert!(rt.find("tools/rename/").is_none());
    rt.update(|s, _| s.projects.search = TextEdit::new(""));
    settle(&mut rt, 31);
    assert!(rt.find("tools/rename/").is_some());
}

#[test]
fn passing_over_rows_redraws_nothing() {
    let mut rt = window(fake::app());
    rt.check_live_only(false);
    (0..60).for_each(|_| _ = rt.frame(0.01));
    let before = rt.stats.rebuilds;
    let rows = ["games/roblox/fish-dive/", "games/godot/swamp/", "apps/desktop/workstation/", "tools/rename/"];
    for row in rows {
        let (_, y) = rt.find(row).unwrap();
        // Between the columns, where no badge has a tooltip.
        rt.pointer_move(700.0, y);
        (0..5).for_each(|_| _ = rt.frame(0.01));
    }
    assert_eq!(rt.stats.rebuilds, before, "each redraw builds every row in sight");
    assert!(rt.state.projects.pan.is_some());
}

#[test]
fn passing_over_many_rows_leaves_one_wait() {
    let mut rt = window(fake::long(100));
    settle(&mut rt, 1.0);
    for i in 0..30_u8 {
        rt.pointer_move(700.0, 200.0 + 40.0 * f32::from(i % 12));
        rt.frame(0.008);
    }
    assert!(rt.state.projects.pan.is_some());
    let waits = fake::waits(&mut rt);
    assert!(waits <= 2, "{waits} waits");
}

#[test]
fn a_project_picked_in_the_taskbar_shows_even_when_filtered_out() {
    let mut rt = window(fake::app());
    rt.update(|s, _| s.projects.filters.group = "Games".into());
    rt.update(|s, tx| show(s, "frameworks/kit/".into(), tx));
    (0..30).for_each(|_| _ = rt.frame(0.05));
    assert!(rt.state.projects.expanded.contains("frameworks/kit/"));
    assert!(rt.find("frameworks/kit/kit-core/-line").is_some());
}

// Frames until what moves has settled, from `from` seconds on.
fn settle(rt: &mut Runtime<App>, from: f64) {
    (0..60).for_each(|i| _ = rt.frame(from + f64::from(i) / 20.0));
}

#[test]
fn rows_a_filter_brings_back_unfold() {
    let mut rt = window(fake::app());
    let y = |rt: &Runtime<App>| rt.find("games/godot/swamp/-line").unwrap().1;
    let open = y(&rt);
    rt.update(|s, _| set_filters(s, |filters| filters.changed = true));
    settle(&mut rt, 1.0);
    assert!(rt.find("games/roblox/fish-dive/-line").is_none());
    let shut = y(&rt);
    rt.click("set-Has changes-remove");
    let mut last = shut;
    for i in 0..60 {
        rt.frame(3.96 + f64::from(i) / 60.0);
        assert!((y(&rt) - last).abs() < 25.0, "it jumps from {last} to {}", y(&rt));
        last = y(&rt);
    }
    assert!((last - open).abs() < 1.0, "it ends at {last}, not {open}");
}

#[test]
fn a_pin_scrolled_down_leaves_what_is_above_it_in_place() {
    let mut rt = window(fake::long(100));
    rt.update(|s, tx| show(s, "tools/tool-50/".into(), tx));
    rt.update(|s, _| s.history = None);
    settle(&mut rt, 1.0);
    let y = |rt: &Runtime<App>, i: usize| rt.find(&format!("tools/tool-{i}/")).unwrap().1;
    let (above, below) = (y(&rt, 48), y(&rt, 52));
    let row = y(&rt, 51) - y(&rt, 50);
    rt.secondary_down(700.0, y(&rt, 50));
    rt.secondary_up(700.0, y(&rt, 50));
    settle(&mut rt, 5.0);
    rt.click_by_role("menuitem", "Pin to the top");
    for i in 0..60 {
        rt.frame(7.96 + f64::from(i) / 60.0);
        assert!((y(&rt, 48) - above).abs() < 1.0, "what's above moves to {}", y(&rt, 48));
    }
    assert!((below - y(&rt, 52) - row).abs() < 1.0, "what's below ends at {}, not a row above {below}", y(&rt, 52));
}

#[test]
fn a_long_list_builds_only_the_rows_near_the_window() {
    let mut rt = window(fake::long(3000));
    settle(&mut rt, 1.0);
    let rows = |rt: &Runtime<App>| (0..3000).filter(|i| rt.find(&format!("tools/tool-{i}/-name")).is_some()).count();
    let built = rows(&rt);
    assert!((1..200).contains(&built), "{built} rows are built");
    assert!(rt.find("tools/tool-2500/").is_none());
    rt.update(|s, tx| show(s, "tools/tool-2500/".into(), tx));
    settle(&mut rt, 5.0);
    let (_, y) = rt.find("tools/tool-2500/").expect("a row far down shows once it's asked for");
    assert!((0.0..780.0).contains(&y), "it's at {y}");
    assert!(rows(&rt) < 200);
}

#[test]
fn a_row_far_down_opens_its_menu() {
    let mut rt = window(fake::long(3000));
    rt.update(|s, tx| show(s, "tools/tool-2500/".into(), tx));
    // It opens the git panel over the list too.
    rt.update(|s, _| s.history = None);
    settle(&mut rt, 1.0);
    let (_, y) = rt.find("tools/tool-2500/").unwrap();
    rt.secondary_down(700.0, y);
    rt.secondary_up(700.0, y);
    settle(&mut rt, 5.0);
    rt.click_by_role("menuitem", "Pin to the top");
    assert_eq!(pins::of(&rt.state), ["tools/tool-2500/"]);
}

#[test]
fn the_list_is_scrolled_as_it_was_after_settings() {
    let mut rt = window(fake::long(3000));
    rt.update(|s, tx| show(s, "tools/tool-2500/".into(), tx));
    settle(&mut rt, 1.0);
    let before = rt.find("tools/tool-2500/");
    assert!(before.is_some());
    rt.update(|s, _| s.view = View::Settings);
    settle(&mut rt, 5.0);
    // A scan that ends meanwhile.
    rt.update(|s, _| {
        let scan = s.projects.scan.clone().unwrap();
        s.projects.show(scan);
    });
    settle(&mut rt, 9.0);
    rt.update(|s, _| s.view = View::Projects);
    settle(&mut rt, 13.0);
    assert_eq!(rt.find("tools/tool-2500/"), before);
}

#[test]
fn an_incorrect_config_shows_on_its_row_and_the_dialog_goes_once_it_is_right() {
    let mut rt = window(fake::broken());
    settle(&mut rt, 1.0);
    let swamp = "games/godot/swamp/";
    rt.click(&format!("{swamp}-problems"));
    settle(&mut rt, 5.0);
    assert!(rt.find("problems-open").is_some());
    assert!(!rt.state.projects.expanded.contains(swamp), "the badge doesn't open the row under it");
    rt.update(|s, _| s.projects.show(Scan { projects: fake::projects() }));
    settle(&mut rt, 9.0);
    assert!(rt.find("problems-open").is_none() && rt.find(&format!("{swamp}-problems")).is_none());
}

#[test]
fn a_window_at_rest_stops_drawing() {
    let mut rt = window(fake::app());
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

#[test]
fn enter_adds_the_typed_tag_once_and_leaving_the_field_adds_nothing() {
    let mut s = fake::app();
    tag_dialog::open(&mut s, "games/godot/swamp/");
    let mut rt = window(s);
    rt.frame(0.1);
    let press = |rt: &mut Runtime<App>, key: Key| {
        rt.key(KeyEvent { key, mods: Mods::default() });
        rt.frame(0.1);
    };
    let tags = |rt: &Runtime<App>| rt.state.projects.tag_dialog.as_ref().unwrap().tags().to_vec();
    let before = tags(&rt);
    press(&mut rt, Key::Text("boss".into()));
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Enter);
    let after = [before, vec!["boss".to_string()]].concat();
    assert_eq!(tags(&rt), after);
    press(&mut rt, Key::Text("loot".into()));
    press(&mut rt, Key::Tab);
    assert_eq!(tags(&rt), after);
}
