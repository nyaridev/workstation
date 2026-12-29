//! Items: one rule's card: what it is with a tick for all of it, then what it found on a line each: the project, the path
//! in it, what to know before it goes, and its size.

// ── Imports ───────────────────────────────
use iro_ui::paint::{Looks, decorate};
use iro_ui::rune::{El, col, el, row, text};
use iro_ui::style::Look;
use iro_ui::{
    Badge, BadgeTone, Button, Checkbox, IconButton, IconSize, Node, Panel, Size, Variant, format_bytes, headless, icons,
};
use workstation_core::cleanup::{Item, Rule, Warning};

use crate::app::App;
use crate::projects;
use crate::theme::{color, face, px, unhovered, words};

// ── Constants ─────────────────────────────
/// How many of a rule's finds show until all are asked for, and how many then: the smaller ones only go with the card's
/// own tick.
const FIRST: usize = 5;
const MOST: usize = 200;
/// The project's column.
const PROJECT: f32 = 208.0;
/// The size's column.
const SIZE: f32 = 64.0;

// ── Private helpers ───────────────────────
fn plural(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

/// What to know before it goes: on its badge, and why in its tooltip.
fn warned(warning: &Warning) -> (String, &'static str) {
    match warning {
        Warning::Uncommitted(n) => (format!("{n} uncommitted"), "Changes that were never committed go with it."),
        Warning::Loose(n) => {
            (plural(*n, "loose commit"), "These commits are on no branch, so nothing else keeps them.")
        }
        Warning::Locked => ("In use".into(), "It's locked in Git, as a tool working in it does."),
        Warning::Repo => ("Git repo inside".into(), "That repo may hold work that's nowhere else."),
        Warning::Unknown => ("Git can't say".into(), "Git couldn't be asked whether anything in it is needed."),
    }
}

/// The project a path is in, and the rest of the path; the whole path for what's in none.
fn placed<'a>(s: &'a App, path: &'a str) -> (Option<&'a str>, &'a str) {
    let around = s.projects.projects().iter().filter(|p| path.starts_with(&p.path));
    match around.max_by_key(|p| p.path.len()) {
        Some(p) => (Some(&p.name), &path[p.path.len()..]),
        None => (None, path),
    }
}

/// Whether every word of `query`, in lowercase, is in an item's project, path or kind.
pub fn matches(s: &App, query: &str, rules: &[Rule], item: &Item) -> bool {
    let kind = rules.iter().find(|rule| rule.id == item.rule).map_or("", |rule| &rule.title);
    let project = placed(s, &item.path).0.unwrap_or_default();
    let text = format!("{project} {} {kind}", item.path).to_lowercase();
    query.split_whitespace().all(|word| text.contains(word))
}

fn line(s: &App, look: &Look, item: &Item) -> El {
    let ticked = s.cleanup.picked.contains(&item.path);
    let l = Looks::of(look.root(), Node::new(&["div", "iro-list-item"]).flag("data-stretched", true));
    let hit = Looks::of(&l.rest, Node::new(&["button", "iro-list-item-hit"]));
    let path = || item.path.clone();
    let flip = {
        let path = path();
        move |s: &mut App| s.cleanup.tick(vec![path.clone()])
    };
    let whole = decorate(el(), &hit)
        .radius(0.0)
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .focus_ring(2.0, -2.0, color(look, "--iro-focus"))
        .label(format!("{}, {}", item.path, format_bytes(item.bytes)))
        .key(format!("pick-{}", item.path));
    let whole = headless::Button::new(whole).pressed(ticked).on_press(flip).build();

    let (project, rest) = placed(s, &item.path);
    let name = words(
        look,
        project.unwrap_or("No project"),
        "--iro-text-sm",
        if project.is_some() { "--iro-fg" } else { "--iro-fg-3" },
    );
    let mono = face(look, &[("font-family", "var(--iro-font-mono)"), ("font-size", "var(--iro-text-xs)")]);
    let place = text(rest.to_string()).font(mono).color(color(look, "--iro-fg-3")).truncate().shrink();
    let badge = item.warning.as_ref().map(|warning| {
        let (label, why) = warned(warning);
        iro_ui::tooltip(Badge::new(label).tone(BadgeTone::Warning).build(look), why)
    });
    let shown = path();
    let open = IconButton::new(&icons::FOLDER_OPEN, "Show in its folder")
        .size(IconSize::Sm)
        .on_press(move |s: &mut App| projects::open_folder(s, folder_of(&shown)))
        .build(look)
        .group_opacity(0.0, 1.0);
    // The line itself is what's clicked; the box only shows it.
    let tick = row().inert().a11y_hidden().child(Checkbox::new(ticked).build(look));
    let gap = px(look, "--iro-space-3");
    let content = row()
        .w_full()
        .min_w(0.0)
        .h(px(look, "--iro-control-lg"))
        .px(px(look, "--iro-space-4"))
        .gap(gap)
        .items_center()
        .child(tick)
        .child(row().w(PROJECT).min_w(0.0).child(name.truncate().shrink()))
        .child(row().grow(1.0).flex_basis(0.0).min_w(0.0).gap(gap).items_center().child(place).children(badge))
        .child(open)
        .child(row().w(SIZE).justify_end().child(words(look, format_bytes(item.bytes), "--iro-text-xs", "--iro-fg-2")));
    decorate(row(), &l)
        .radius(0.0)
        .w_full()
        .hover_group()
        .child(whole)
        .child(content)
        .key(format!("item-{}", item.path))
}

/// The folder an item is in, or the item itself when that's a folder.
fn folder_of(path: &str) -> String {
    if path.ends_with('/') { path.into() } else { path.rfind('/').map_or(String::new(), |at| path[..=at].into()) }
}

// ── Public API ────────────────────────────
/// A rule's card.
pub fn card(s: &App, look: &Look, rule: &Rule, found: &[&Item]) -> El {
    let state = &s.cleanup;
    let ticked = found.iter().filter(|item| state.picked.contains(&item.path)).count();
    // What needs a look first is ticked one by one.
    let safe: Vec<String> = found.iter().filter(|item| item.warning.is_none()).map(|item| item.path.clone()).collect();
    let all = !safe.is_empty() && safe.iter().all(|path| state.picked.contains(path));
    let bytes = found.iter().map(|item| item.bytes).sum();
    let tick = Checkbox::new(all)
        .key(format!("all-{}", rule.id))
        .indeterminate(ticked > 0 && !all)
        .aria_label(format!("All {}", rule.title))
        .disabled(safe.is_empty())
        .on_toggle(move |s: &mut App| s.cleanup.tick(safe.clone()))
        .build(look);
    let title = text(rule.title.clone()).font(face(look, &[("font-weight", "500")])).color(color(look, "--iro-fg"));
    let count = words(look, found.len().to_string(), "--iro-text-sm", "--iro-fg-4");
    let gap = px(look, "--iro-space-2");
    let head = row()
        .w_full()
        .px(px(look, "--iro-space-4"))
        .py(px(look, "--iro-space-3"))
        .gap(px(look, "--iro-space-3"))
        .items_center()
        .child(tick)
        .child(
            col()
                .grow(1.0)
                .flex_basis(0.0)
                .min_w(0.0)
                .child(row().gap(gap).items_center().child(title).child(count))
                .child(words(look, rule.about.clone(), "--iro-text-xs", "--iro-fg-3").wrap()),
        )
        .child(words(look, format_bytes(bytes), "--iro-text-sm", "--iro-fg"));

    let whole = state.whole.contains(&rule.id);
    let most = if whole { MOST } else { FIRST };
    let edge = color(look, "--iro-line");
    let lines = found.iter().take(most).map(|item| {
        let line = line(s, look, item);
        let key = format!("line-{}", item.path);
        col().w_full().border_sides([1.0, 0.0, 0.0, 0.0], edge).border_layout().child(line).key(key)
    });
    let rest = found.len().saturating_sub(most);
    let foot = (found.len() > FIRST).then(|| {
        let id = rule.id.clone();
        let label = if whole { "Show fewer".into() } else { format!("Show {rest} more") };
        let more = Button::new(label).key(format!("more-{id}")).size(Size::Sm).variant(Variant::Ghost);
        let more = more.on_press(move |s: &mut App| {
            if !s.cleanup.whole.remove(&id) {
                s.cleanup.whole.insert(id.clone());
            }
        });
        let left = (whole && rest > 0)
            .then(|| words(look, format!("{} are smaller", plural(rest, "other")), "--iro-text-xs", "--iro-fg-3"));
        row()
            .w_full()
            .px(px(look, "--iro-space-2"))
            .py(px(look, "--iro-space-1"))
            .gap(gap)
            .items_center()
            .border_sides([1.0, 0.0, 0.0, 0.0], edge)
            .border_layout()
            .child(more.build(look))
            .children(left)
            .key("foot")
    });
    let inside = col().w_full().child(head).children(lines).children(foot);
    // Its lines reach its edges, so they take the room its padding would.
    unhovered(Panel::new().build(look, |_| inside).w_full().px(0.0).py(0.0).clip_rounded(px(look, "--iro-radius-xl")))
}
