//! Page: what can go and how much room it takes, the button that moves what's ticked and a search, then a card for each rule
//! that found something, the largest first. A bar shows how far a running search is.

// ── Imports ───────────────────────────────
use iro_ui::rune::{Align, El, ScrollSpec, TextEdit, col, row, text};
use iro_ui::style::Look;
use iro_ui::{
    Button, EmptyState, IconButton, IconSize, Node, ProgressBar, Size, TextField, Variant, format_bytes, icons,
};
use workstation_core::cleanup::{Item, Rule, rules};

use super::{BIN, items, search};
use crate::app::App;
use crate::shell::center;
use crate::theme::{color, face, px, styled, words};
use crate::{motion, when};

// ── Private helpers ───────────────────────
fn progress(look: &Look, done: f32) -> El {
    ProgressBar::new(Some(done)).small(true).label("Searching every folder").build(look)
}

fn percent(done: f32) -> String {
    format!("{}%", (done * 100.0).round())
}

/// The field that narrows what's shown, as round as the project list's.
fn finder(s: &App, look: &Look) -> El {
    let round = look.root().child(styled(Node::new(&["div"]), &[("--iro-radius-md", "999px")]));
    TextField::new("cleanup-find", &s.cleanup.query)
        .label("Search what was found")
        .placeholder("Search by project, path or kind")
        .start(&icons::SEARCH)
        .size(Size::Lg)
        .on_edit(|s: &mut App| &mut s.cleanup.query)
        .search(|s: &mut App| s.cleanup.query = TextEdit::new(""))
        .build(&round)
        .w_full()
}

/// How much there is, how old that answer is, and what to do with it. `shown` is what the search leaves.
fn head(s: &App, look: &Look, shown: &[&Item]) -> El {
    let state = &s.cleanup;
    let all = state.items();
    let big =
        [("font-family", "var(--iro-font-display)"), ("font-size", "var(--iro-text-2xl)"), ("font-weight", "600")];
    let total = format_bytes(all.iter().map(|item| item.bytes).sum());
    let total = text(format!("{total} can go")).font(face(look, &big)).color(color(look, "--iro-fg"));
    let ago = when::ago(state.at, when::now()).unwrap_or_else(|| "over a month ago".into());
    let places = if all.len() == 1 { "1 place".into() } else { format!("{} places", all.len()) };
    let small = |s: String| words(look, s, "--iro-text-sm", "--iro-fg-3");
    let under = match state.searching {
        // The number comes last, so the bar stays put as it grows.
        Some(done) => row()
            .gap(px(look, "--iro-space-3"))
            .items_center()
            .child(small("Searching again…".into()))
            .child(progress(look, done).w(px(look, "--iro-space-6") * 5.0))
            .child(small(percent(done))),
        None if shown.len() < all.len() => {
            let bytes = format_bytes(shown.iter().map(|item| item.bytes).sum());
            small(format!("{} of {places} match, {bytes}", shown.len()))
        }
        None => small(format!("In {places}, searched {ago}")),
    };

    let ticked: u64 = state.ticked().map(|item| item.bytes).sum();
    let none = state.ticked().next().is_none();
    let label = if none { format!("Move to {BIN}") } else { format!("Move {} to {BIN}", format_bytes(ticked)) };
    let go = Button::new(label).key("cleanup-remove").icon(&icons::TRASH).variant(Variant::Primary).disabled(none);
    let edit = Button::new("Edit list").key("cleanup-edit").icon(&icons::LIST_CHECKS);
    let again = IconButton::new(&icons::REFRESH, "Search again").key("cleanup-again").size(IconSize::Md);
    let buttons = row()
        .gap(px(look, "--iro-space-2"))
        .items_center()
        .child(again.loading(state.searching.is_some()).on_press(search).build(look))
        .child(edit.on_press(|s: &mut App| s.cleanup.editing = true).build(look))
        .child(go.on_press(|s: &mut App| s.cleanup.ask()).build(look));
    let top = row()
        .w_full()
        .gap(px(look, "--iro-space-4"))
        .items_center()
        .child(col().grow(1.0).flex_basis(0.0).min_w(0.0).child(total).child(under))
        .child(buttons);
    col()
        .w_full()
        .gap(px(look, "--iro-space-3"))
        .px(px(look, "--iro-space-4"))
        .py(px(look, "--iro-space-3"))
        .border_sides([0.0, 0.0, 1.0, 0.0], color(look, "--iro-line"))
        .child(top)
        .children((!all.is_empty()).then(|| finder(s, look)))
}

/// Each rule that found something with what it found, the one with the most first.
fn by_rule<'a>(list: &'a [Rule], all: &[&'a Item]) -> Vec<(&'a Rule, Vec<&'a Item>)> {
    let of = |rule: &'a Rule| (rule, all.iter().copied().filter(|item| item.rule == rule.id).collect::<Vec<_>>());
    let mut cards: Vec<_> = list.iter().map(of).filter(|(_, items)| !items.is_empty()).collect();
    cards.sort_by_key(|(_, items)| std::cmp::Reverse(items.iter().map(|item| item.bytes).sum::<u64>()));
    cards
}

// ── Public API ────────────────────────────
pub fn view(s: &App, look: &Look) -> El {
    // In a box of its own: whoever draws the page gives it one key, and the spinner would turn into the page's heading.
    col().w_full().grow(1.0).min_h(0.0).child(shown(s, look))
}

/// The search while it's the first one, then what it found.
fn shown(s: &App, look: &Look) -> El {
    let state = &s.cleanup;
    if s.workstations.current().is_none_or(|w| !w.available) {
        let gone = EmptyState::new("This workstation isn't there right now.").warning(true);
        return center(look, gone.build(look)).key("cleanup-gone");
    }
    if state.found.is_none() && state.searching.is_none() {
        let stopped = EmptyState::new("The search stopped.").warning(true);
        let stopped =
            stopped.action(|c| vec![Button::new("Search again").key("cleanup-retry").on_press(search).build(c)]);
        return motion::page(look, "cleanup-stopped", center(look, stopped.build(look)));
    }
    if state.found.is_none() {
        let done = state.searching.unwrap_or(0.0);
        // As wide for every number: one that gets wider would glide to its new place, and stick out past the bar meanwhile.
        let number = words(look, percent(done), "--iro-text-sm", "--iro-fg-3");
        let number = number.w(px(look, "--iro-space-6") * 2.0).align(Align::End);
        let line = row()
            .w_full()
            .child(words(look, "Searching every folder", "--iro-text-sm", "--iro-fg-2").grow(1.0))
            .child(number);
        let bar = progress(look, done).w_full();
        let inside = col().w(px(look, "--iro-space-6") * 12.0).gap(px(look, "--iro-space-3")).child(line).child(bar);
        return motion::page(look, "cleanup-search", center(look, inside));
    }
    let list = rules(&s.settings.cleanup);
    let query = state.query.text.to_lowercase();
    let all = query.trim().is_empty();
    let shown: Vec<&Item> = state.items().iter().filter(|item| all || items::matches(s, &query, &list, item)).collect();
    let cards = by_rule(&list, &shown);
    let nothing = cards.is_empty().then(|| {
        let screen = if state.items().is_empty() {
            EmptyState::new("Nothing to clean up.").icon(&icons::BROOM).text("Edit list has what's looked for.")
        } else {
            EmptyState::new("No matches").icon(&icons::SEARCH).text("Try a project, a folder or a kind.")
        };
        row().w_full().justify_center().child(screen.build(look)).key("cleanup-nothing")
    });
    let pad = px(look, "--iro-space-4");
    let cards = cards.into_iter().map(|(rule, found)| {
        let card = items::card(s, look, rule, &found);
        card.key(format!("cleanup-{}", rule.id))
    });
    let inside = col().w_full().px(pad).py(pad).gap(pad).children(cards).children(nothing);
    let body = col().w_full().grow(1.0).flex_basis(0.0).min_h(0.0).scroll(ScrollSpec::default()).key("cleanup-list");
    let page = col().w_full().grow(1.0).min_h(0.0).child(head(s, look, &shown)).child(body.child(inside));
    motion::page(look, "cleanup-found", page)
}
