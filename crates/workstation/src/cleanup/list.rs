//! List: the panel with what Cleanup looks for: a name to add, the user's own ones to take off again, and the app's own to
//! turn on and off. Every change is saved and searched for at once.

// ── Imports ───────────────────────────────
use iro_ui::rune::{El, Tx, col, row};
use iro_ui::style::Look;
use iro_ui::{Button, IconButton, IconSize, SectionTitle, Switch, TextField, icons};
use workstation_core::cleanup::{Rule, checked_name, rules};
use workstation_core::settings::Own;

use super::change;
use crate::app::App;
use crate::panels;
use crate::settings::rows::setting;
use crate::shell::on_enter;
use crate::theme::{px, words};

// ── Private helpers ───────────────────────
fn add(s: &mut App, tx: &mut Tx) {
    if s.cleanup.name.text.trim().is_empty() {
        return tx.focus("cleanup-name", true);
    }
    let beside = s.cleanup.beside.text.trim().to_string();
    let own = checked_name(&s.cleanup.name.text).and_then(|name| {
        let beside = if beside.is_empty() { beside } else { checked_name(&beside)? };
        let own = Own { name, beside };
        let known = s.settings.cleanup.own.contains(&own);
        if known { Err(format!("{} is on the list already.", own.name)) } else { Ok(own) }
    });
    match own {
        Ok(own) => {
            // Emptied, not new: the focus would go to the panel's ×.
            s.cleanup.name.replace_text("");
            s.cleanup.beside.replace_text("");
            s.cleanup.refused = None;
            change(s, |list| list.own.insert(0, own));
        }
        Err(why) => s.cleanup.refused = Some((s.cleanup.name.text.clone(), why)),
    }
}

/// The two fields and their button.
fn form(s: &App, look: &Look) -> El {
    let state = &s.cleanup;
    let name = TextField::new("cleanup-name", &state.name)
        .label("Name")
        .placeholder("Name, like *.bak")
        .invalid(state.refusal().is_some())
        .on_edit(|s: &mut App| &mut s.cleanup.name);
    let beside = TextField::new("cleanup-beside", &state.beside)
        .label("Only next to")
        .placeholder("Only next to… (optional)")
        .on_edit(|s: &mut App| &mut s.cleanup.beside);
    let half = |field: El| row().grow(1.0).flex_basis(0.0).min_w(0.0).child(on_enter(field.w_full(), add));
    let gap = px(look, "--iro-space-2");
    let fields = row()
        .w_full()
        .gap(gap)
        .items_center()
        .child(half(name.build(look)))
        .child(half(beside.build(look)))
        .child(Button::new("Add").key("cleanup-add").on_press(add).build(look));
    let help = "A file or folder name anywhere in the workstation. * stands for any text, and capitals count.";
    let (says, tone) = state.refusal().map_or((help, "--iro-fg-3"), |why| (why, "--iro-danger"));
    col().w_full().gap(gap).child(fields).child(words(look, says, "--iro-text-xs", tone).wrap())
}

fn own_line(look: &Look, first: bool, rule: Rule) -> El {
    let label = format!("Take {} off the list", rule.title);
    let id = rule.id.clone();
    let off = move |s: &mut App| change(s, |list| list.own.retain(|own| own.id() != id));
    let button = IconButton::new(&icons::CLOSE, label).key(format!("off-{}", rule.id)).size(IconSize::Sm);
    setting(first, &rule.title, move |c| button.on_press(off).build(c)).description(rule.about).build(look)
}

fn known_line(look: &Look, first: bool, rule: Rule) -> El {
    // The most telling names: a long row of them says less.
    let names = rule.names.iter().take(4).cloned().collect::<Vec<_>>().join(", ");
    let more = if rule.names.len() > 4 { "…" } else { "" };
    let about = if names.is_empty() { rule.about } else { format!("{names}{more}: {}", rule.about) };
    let (id, title, on) = (rule.id, rule.title.clone(), rule.on);
    let flip = move |s: &mut App| change(s, |list| _ = list.switched.insert(id.clone(), !on));
    let switch = move |c: &std::rc::Rc<iro_ui::Computed>| {
        Switch::new(on).key(format!("rule-{title}")).aria_label(title).on_toggle(flip).build(c)
    };
    setting(first, &rule.title, switch).description(about).wrap(true).build(look)
}

fn section(look: &Look, title: &str, lines: Vec<El>) -> El {
    // Wider by the rows' own inset, so they line up with the title.
    let out = -px(look, "--iro-space-3");
    let lines = col().mx(out).children(lines);
    col().w_full().child(SectionTitle::new(title).build(look)).child(lines).key(title.to_string())
}

// ── Public API ────────────────────────────
/// Draws the panel while it's open.
pub fn view(s: &App, look: &Look, layer: &mut Vec<El>) {
    if !s.cleanup.editing {
        return;
    }
    let (own, known): (Vec<Rule>, Vec<Rule>) = rules(&s.settings.cleanup).into_iter().partition(|rule| rule.own);
    let own: Vec<El> = own.into_iter().enumerate().map(|(i, rule)| own_line(look, i == 0, rule)).collect();
    let known = known.into_iter().enumerate().map(|(i, rule)| known_line(look, i == 0, rule)).collect();
    let body = col()
        .w_full()
        .gap(px(look, "--iro-space-5"))
        .child(form(s, look).key("form"))
        .children((!own.is_empty()).then(|| section(look, "Yours", own)))
        .child(section(look, "Built in", known));
    panels::build(s, look, panels::Panel::Cleanup, "What to look for", |_| Vec::new(), body, layer);
}
