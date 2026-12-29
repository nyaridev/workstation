//! Tag dialog: edits a registered project's tags. The project's own ones are chips at the top; under them one field finds
//! a tag or adds a new one, over a list of every tag in use to tick. Save writes them to its `.workstation`, Cancel leaves
//! them.

// ── Imports ───────────────────────────────
use iro_ui::rune::{El, GridTrack, TextEdit, Tx, col, row, text};
use iro_ui::style::Look;
use iro_ui::{
    Button, Checkbox, Chip, ChipSize, Dialog, Notice, NoticeTone, ScrollArea, SectionTitle, Size, TextField, Variant,
    icons,
};
use workstation_core::scan;

use super::fields::to_tag;
use super::reload;
use super::tag_sections::{TagCount, tag_sections};
use crate::app::App;
use crate::shell::on_enter;
use crate::theme::{color, face, px, words};

// ── State ─────────────────────────────────
/// The dialog open on a project.
pub struct State {
    path: String,
    /// The project's name.
    name: String,
    tags: Vec<String>,
    /// Every tag that was on since it opened, so an unticked new one stays in the list.
    seen: Vec<String>,
    typed: TextEdit,
    saving: bool,
    error: Option<String>,
}

impl State {
    fn set(&mut self, tag: &str, on: bool) {
        self.tags.retain(|t| t != tag);
        if on {
            self.tags.push(tag.to_string());
            if !self.seen.iter().any(|t| t == tag) {
                self.seen.push(tag.to_string());
            }
        }
    }

    #[cfg(test)]
    pub fn tags(&self) -> &[String] {
        &self.tags
    }

    fn add_typed(&mut self) {
        let tag = to_tag(&self.typed.text);
        if !tag.is_empty() {
            self.set(&tag, true);
            // A new one would lose the focus, which goes to the dialog's × then.
            self.typed.replace_text("");
        }
    }
}

// ── Private helpers ───────────────────────
fn with(s: &mut App, change: impl FnOnce(&mut State)) {
    if let Some(dialog) = &mut s.projects.tag_dialog {
        change(dialog);
    }
}

fn close(s: &mut App) {
    s.projects.tag_dialog = None;
}

fn save_tags(s: &mut App) {
    let Some(root) = super::root(s) else { return };
    let Some(dialog) = &mut s.projects.tag_dialog else { return };
    (dialog.saving, dialog.error) = (true, None);
    let (path, tags) = (dialog.path.clone(), dialog.tags.clone());
    s.jobs.run(
        "save tags",
        move |_| scan::set_tags(&root, &path, tags),
        |s, saved, _| match saved {
            Ok(()) => {
                close(s);
                reload(s);
            }
            Err(error) => with(s, |dialog| (dialog.saving, dialog.error) = (false, Some(error))),
        },
    );
}

/// The tags in use to tick, three to a line, each with how many projects have it.
fn sections(dialog: &State, all: &[TagCount], typed: &str, look: &Look) -> El {
    let gap = px(look, "--iro-space-2");
    let count_font = {
        let mut font = face(look, &[("font-variant-numeric", "tabular-nums")]);
        font.features = "'tnum' 1";
        font
    };
    let choice = |(tag, n): &TagCount| {
        let on = dialog.tags.contains(tag);
        let picked = tag.clone();
        let check = Checkbox::new(on)
            .key(format!("tag-{tag}"))
            .label(tag.clone())
            .on_toggle(move |s: &mut App| with(s, |dialog| dialog.set(&picked, !on)))
            .build(look);
        let count = (*n > 0).then(|| text(n.to_string()).font(count_font).color(color(look, "--iro-fg-4")));
        row().gap(gap).items_center().min_w(0.0).child(check.grow(1.0).shrink()).children(count)
    };
    let mut list = col().w_full().gap(px(look, "--iro-space-4"));
    for (title, tags) in tag_sections(all, typed) {
        let grid = row()
            .w_full()
            .grid_columns(&[GridTrack::fr(1.0), GridTrack::fr(1.0), GridTrack::fr(1.0)])
            .gaps(gap, px(look, "--iro-space-5"))
            .children(tags.iter().map(choice));
        list = list.child(col().w_full().child(SectionTitle::new(title).build(look)).child(grid).key(title));
    }
    list
}

// ── Public API ────────────────────────────
/// Opens the dialog on a project.
pub fn open(s: &mut App, path: &str) {
    let Some(p) = s.projects.find(path) else { return };
    s.projects.tag_dialog = Some(State {
        path: p.path.clone(),
        name: p.name.clone(),
        tags: p.tags.clone(),
        seen: p.tags.clone(),
        typed: TextEdit::new(""),
        saving: false,
        error: None,
    });
}

pub fn view(s: &App, look: &Look, layer: &mut Vec<El>) {
    let Some(dialog) = &s.projects.tag_dialog else { return };
    let typed = to_tag(&dialog.typed.text);
    let in_use = &s.projects.tags;
    let new = dialog.seen.iter().filter(|tag| !in_use.iter().any(|(t, _)| t == *tag)).map(|tag| (tag.clone(), 0));
    let all: Vec<TagCount> = in_use.iter().cloned().chain(new).collect();
    let is_new = !typed.is_empty() && !all.iter().any(|(tag, _)| *tag == typed);

    let body = |_: &std::rc::Rc<iro_ui::Computed>| {
        let chips = dialog.tags.iter().map(|tag| {
            let gone = tag.clone();
            Chip::new(format!("#{tag}"))
                .key(format!("own-{tag}"))
                .size(ChipSize::Sm)
                .selected(true)
                .on_remove(format!("Remove {tag}"), move |s: &mut App| with(s, |dialog| dialog.set(&gone, false)))
                .build(look)
        });
        // As tall as one line of chips even without any, so the first one moves nothing.
        let mut own = row().w_full().flex_wrap().gap(px(look, "--iro-space-1")).items_center();
        own = own.min_h(px(look, "--iro-space-5")).label("Tags of this project").children(chips);
        if dialog.tags.is_empty() {
            own = own.child(words(look, "No tags yet", "--iro-text-xs", "--iro-fg-3"));
        }
        // Ready to type in at once; the dialog itself would start on the first chip's ×.
        let field = TextField::new("tag-field", &dialog.typed)
            .label("Find or add a tag")
            .placeholder("Find or add a tag")
            .start(&icons::SEARCH)
            .on_edit(|s: &mut App| &mut s.projects.tag_dialog.as_mut().expect("the dialog is open").typed)
            .build(look)
            .w_full()
            .on_mount(|_: &mut App, tx: &mut Tx| tx.focus("tag-field", true));
        let field = on_enter(field, |s, _| with(s, State::add_typed));
        let error = dialog.error.as_ref().map(|e| Notice::new(e).tone(NoticeTone::Danger).build(look));
        let add = is_new.then(|| {
            let add = Button::new(format!("Add #{typed}")).key("add-tag").size(Size::Sm).variant(Variant::Ghost);
            let add = add.icon(&icons::PLUS).on_press(|s: &mut App| with(s, State::add_typed)).build(look);
            // Its icon starts where the checkboxes do.
            row().ml(-px(look, "--iro-space-2")).child(add)
        });
        let inside = col().w_full().children(add).child(sections(dialog, &all, &typed, look));
        // One height whatever is typed, so the window doesn't jump.
        let height = px(look, "--iro-space-6") * 10.0;
        let list = ScrollArea::new("tag-list").fade(true).max_height(height).label("Tags in use");
        col()
            .w_full()
            .gap(px(look, "--iro-space-3"))
            .child(own)
            .child(field)
            .children(error)
            .child(list.build(look, |_| inside).h(height).w_full())
    };
    Dialog::new("tags", true)
        .title(format!("Tags of {}", dialog.name))
        .width(608.0)
        .body(body)
        .footer(|c| {
            let cancel = Button::new("Cancel").key("tags-cancel").variant(Variant::Ghost).on_press(close);
            let save = Button::new("Save tags").key("tags-save").variant(Variant::Primary).loading(dialog.saving);
            row().gap(px(look, "--iro-space-2")).child(cancel.build(c)).child(save.on_press(save_tags).build(c))
        })
        .on_close(close)
        .build(look, layer);
}
