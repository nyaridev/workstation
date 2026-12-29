//! Rows: a settings card, and one setting on one line of it: its name and what it does, then its control at the end.

// ── Imports ───────────────────────────────
use std::rc::Rc;

use iro_ui::rune::{El, Icon, col};
use iro_ui::style::Look;
use iro_ui::{Button, Computed, ListItem, Panel, SectionTitle, Switch};

use crate::app::App;
use crate::theme::{px, unhovered};

/// A card with its title, the title's buttons and its rows.
pub fn card<const N: usize>(look: &Look, icon: &'static Icon, title: &str, buttons: [Button; N], rows: Vec<El>) -> El {
    let space = px(look, "--iro-space-3");
    // Wider by the rows' own inset, so names start with the section's icon and controls end with its buttons, and as
    // close to the card's bottom as its title is to the top.
    let list = col().mx(-space).mb(-space).children(rows);
    let title = SectionTitle::new(title).icon(icon).actions(buttons).build(look);
    let inside = col().w_full().gap(px(look, "--iro-space-1")).items_stretch().child(title).child(list);
    unhovered(Panel::new().build(look, |_| inside).w_full())
}

/// A setting with any control; the control carries its own name.
pub fn setting<'a>(first: bool, label: &str, control: impl FnOnce(&Rc<Computed>) -> El + 'a) -> ListItem<'a> {
    let row = ListItem::new(label).actions(control);
    if first { row } else { row.follows(false) }
}

/// A setting that's on or off.
pub fn switch(look: &Look, first: bool, label: &str, hint: &str, on: bool, flip: impl Fn(&mut App) + 'static) -> El {
    let name = label.to_string();
    let row =
        setting(first, label, move |c| Switch::new(on).key(name.clone()).aria_label(name).on_toggle(flip).build(c));
    let row = if hint.is_empty() { row } else { row.description(hint) };
    row.build(look)
}
