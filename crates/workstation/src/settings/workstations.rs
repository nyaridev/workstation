//! Workstations: every saved workstation, the open one marked, with Open and Remove from list; then Add and Set up new.
//! Removing only forgets it: the folder stays as it is.

// ── Imports ───────────────────────────────
use iro_ui::rune::{El, Tx, row, text};
use iro_ui::style::Look;
use iro_ui::{Badge, BadgeTone, Button, Size, Variant, icons};
use workstation_core::workstations::Entry;

use super::rows::{card, setting};
use crate::app::App;
use crate::shell::Confirm;
use crate::theme::{color, face, px};
use crate::workstations::{add, open, remove, set_up};

// ── Private helpers ───────────────────────
fn line(look: &Look, first: bool, w: &Entry, is_open: bool) -> El {
    let gap = px(look, "--iro-space-2");
    let buttons = |c: &std::rc::Rc<iro_ui::Computed>| {
        let (opened, removed) = (w.root.clone(), w.root.clone());
        let open = (!is_open && w.available).then(|| {
            let button = Button::new("Open").key(format!("open-{}", w.root.display())).size(Size::Sm);
            button.on_press(move |s: &mut App| open(s, opened.clone())).build(c)
        });
        let remove = Button::new("Remove from list")
            .key(format!("remove-{}", w.root.display()))
            .size(Size::Sm)
            .variant(Variant::Ghost)
            .on_press(move |s: &mut App| s.settings_page.removing = Some(removed.clone()));
        row().gap(gap).children(open).child(remove.build(c))
    };
    let badges = |c: &std::rc::Rc<iro_ui::Computed>| {
        let open = is_open.then(|| Badge::new("Open").tone(BadgeTone::Accent).build(c));
        let gone = (!w.available).then(|| Badge::new("Not found").tone(BadgeTone::Warning).build(c));
        row().gap(gap).children(open).children(gone)
    };
    let mono = face(look, &[("font-family", "var(--iro-font-mono)"), ("font-size", "var(--iro-text-xs)")]);
    let root = text(w.root.display().to_string()).font(mono).color(color(look, "--iro-fg-3")).selectable(true);
    let mut row = setting(first, &w.name, buttons).description_more(|_| root);
    if is_open || !w.available {
        row = row.title_end(badges);
    }
    row.build(look)
}

// ── Public API ────────────────────────────
/// The Workstations section.
pub fn section(s: &App, look: &Look) -> El {
    let Some(listing) = &s.workstations.listing else { return row() };
    let lines = listing.workstations.iter().enumerate();
    let lines = lines.map(|(i, w)| line(look, i == 0, w, Some(&w.root) == listing.open.as_ref())).collect();
    let more = Button::new("Add…").key("add-workstation").size(Size::Sm).icon(&icons::PLUS);
    let new = Button::new("Set up new…").key("set-up-workstation").size(Size::Sm);
    let buttons =
        [more.on_press(|_: &mut App, tx: &mut Tx| add(tx)), new.on_press(|_: &mut App, tx: &mut Tx| set_up(tx))];
    card(look, &icons::FOLDERS, "Workstations", buttons, lines)
}

/// Asks before a workstation leaves the list.
pub fn dialogs(s: &App, look: &Look, layer: &mut Vec<El>) {
    let Some(root) = &s.settings_page.removing else { return };
    let listed = s.workstations.listing.iter().flat_map(|listing| &listing.workstations);
    let Some(w) = listed.clone().find(|w| w.root == *root) else { return };
    let question = Confirm {
        key: "remove",
        title: format!("Remove \"{}\" from the list?", w.name),
        description: "Its folder and files stay as they are.".into(),
        confirm: "Remove",
        variant: Variant::Danger,
        busy: false,
    };
    question.build(
        look,
        layer,
        |s: &mut App| s.settings_page.removing = None,
        |s: &mut App| {
            if let Some(root) = s.settings_page.removing.take() {
                remove(s, root);
            }
        },
    );
}
