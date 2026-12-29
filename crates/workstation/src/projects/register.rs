//! Register: writes a `.workstation` into a project folder that has none, from a form under its row prefilled with what's
//! on disk.

// ── Imports ───────────────────────────────
use iro_ui::headless::ComboboxState;
use iro_ui::rune::{El, GridTrack, TextEdit, col, row};
use iro_ui::style::Look;
use iro_ui::{
    Button, Chip, ChipSize, Field, Notice, NoticeTone, Panel, Select, SelectOption, TagInput, TextField, Variant, icons,
};
use workstation_core::scan::{self, Entry, KINDS, STATUSES};

use super::fields::{starting_status, to_tag};
use super::reload;
use super::tag_sections::TagCount;
use crate::app::App;
use crate::shell::on_enter;
use crate::theme::px;

// ── Constants ─────────────────────────────
/// How many suggested tags to show.
const SUGGESTED: usize = 12;

// ── State ─────────────────────────────────
/// The form open on a project.
pub struct State {
    path: String,
    kind: String,
    status: String,
    name: TextEdit,
    description: TextEdit,
    /// Comma-separated.
    stack: TextEdit,
    owner: TextEdit,
    tags: Vec<String>,
    typed_tag: TextEdit,
    pickers: [ComboboxState; 2],
    saving: bool,
    error: Option<String>,
}

impl State {
    pub fn is_for(&self, path: &str) -> bool {
        self.path == path
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    fn entry(&self) -> Entry {
        let text = |edit: &TextEdit| edit.text.trim().to_string();
        Entry {
            name: text(&self.name),
            path: self.path.clone(),
            kind: self.kind.clone(),
            stack: self.stack.text.split(',').map(str::trim).filter(|s| !s.is_empty()).map(String::from).collect(),
            owner: Some(text(&self.owner)).filter(|owner| !owner.is_empty()),
            status: self.status.clone(),
            description: text(&self.description),
            tags: self.tags.clone(),
            ..Entry::default()
        }
    }
}

// ── Private helpers ───────────────────────
// Its fields' way into the app's state: they're drawn only while the form is open.
fn form(s: &mut App) -> &mut State {
    s.projects.register.as_mut().expect("the form is open")
}

fn change_tags(form: &mut State, tags: Vec<String>) {
    form.tags.clear();
    for tag in tags.iter().map(|tag| to_tag(tag)).filter(|tag| !tag.is_empty()) {
        if !form.tags.contains(&tag) {
            form.tags.push(tag);
        }
    }
}

fn save(s: &mut App) {
    let Some(root) = super::root(s) else { return };
    let form = form(s);
    if form.saving {
        return;
    }
    (form.saving, form.error) = (true, None);
    let entry = form.entry();
    let asked = form.path.clone();
    s.jobs.run("register", move |_| scan::register(&root, entry), move |s, answer, _| saved(s, &asked, answer));
}

/// Closes the form for `path` once it's saved, or says in it why it couldn't be.
fn saved(s: &mut App, path: &str, answer: Result<(), String>) {
    let form = s.projects.register.as_mut().filter(|form| form.is_for(path));
    match (answer, form) {
        (Err(error), Some(form)) => (form.saving, form.error) = (false, Some(error)),
        (Err(_), None) => {}
        (Ok(()), _) => {
            s.projects.register = None;
            reload(s);
        }
    }
}

// ── Public API ────────────────────────────
/// Opens the form under a project's row.
pub fn open(s: &mut App, path: &str) {
    let Some(p) = s.projects.find(path) else { return };
    // As workstation-file.md says: the remote's owner, "local" for a repo without one, empty for a plain folder.
    let owner = s.projects.git.get(path).map_or(String::new(), |git| git.owner.clone().unwrap_or("local".into()));
    s.projects.register = Some(State {
        path: p.path.clone(),
        kind: p.kind.clone(),
        status: starting_status(&p.kind).into(),
        name: TextEdit::new(p.name.clone()),
        description: TextEdit::new(""),
        stack: TextEdit::new(""),
        owner: TextEdit::new(owner),
        tags: Vec::new(),
        typed_tag: TextEdit::new(""),
        pickers: Default::default(),
        saving: false,
        error: None,
    });
    let Some(root) = super::root(s) else { return };
    let path = path.to_string();
    let asked = path.clone();
    s.jobs.run(
        "guess stack",
        move |_| scan::guess_stack(&root, &path),
        move |s, stack, _| {
            let form = s.projects.register.as_mut().filter(|form| form.is_for(&asked) && form.stack.text.is_empty());
            if let (Some(form), Ok(stack)) = (form, stack) {
                form.stack = TextEdit::new(stack.join(", "));
            }
        },
    );
}

pub fn view(form_now: &State, in_use: &[TagCount], look: &Look, layer: &mut Vec<El>) -> El {
    let gap = px(look, "--iro-space-3");
    let field = |label: &str, hint: &str, key: &str, edit: &TextEdit, lens: fn(&mut State) -> &mut TextEdit| {
        let field = if hint.is_empty() { Field::new(label) } else { Field::new(label).hint(hint) };
        field.build(look, &["span", "iro-text-field"], |body, name| {
            let field = TextField::new(format!("register-{key}"), edit).label(name);
            on_enter(field.on_edit(move |s: &mut App| lens(form(s))).build(body).w_full(), |s, _| save(s))
        })
    };
    let mut select = |i: usize, label: &str, values: &[&str], now: &str, set: fn(&mut State, &str)| {
        let options: Vec<_> = values.iter().map(|value| SelectOption::new(*value, *value)).collect();
        Field::new(label).build(look, &["div", "iro-select"], |body, name| {
            Select::new(format!("register-{i}"), &options, &form_now.pickers[i])
                .value(Some(now))
                .label(name)
                .on_choose(
                    move |s: &mut App| &mut form(s).pickers[i],
                    move |s: &mut App, picked, _| set(form(s), picked),
                )
                .build(body, layer)
                .w_full()
        })
    };
    let kind = select(0, "Kind", &KINDS, &form_now.kind, |form, kind| form.kind = kind.into());
    let status = select(1, "Status", &STATUSES, &form_now.status, |form, status| form.status = status.into());

    let half = |a: El, b: El| {
        let tracks = [GridTrack::fr(1.0), GridTrack::fr(1.0)];
        row().w_full().grid_columns(&tracks).gaps(gap, gap).items_start().child(a).child(b)
    };
    let tags = Field::new("Tags").build(look, &["div", "iro-tag-input"], |body, name| {
        TagInput::new("register-tags", &form_now.tags, &form_now.typed_tag)
            .placeholder("Type a tag, then Enter")
            .label(name)
            .on_change(|s: &mut App| &mut form(s).typed_tag, |s: &mut App, tags, _| change_tags(form(s), tags))
            .build(body)
            .w_full()
    });
    let unused = in_use.iter().map(|(tag, _)| tag).filter(|tag| !form_now.tags.contains(tag)).take(SUGGESTED);
    let suggested = unused.map(|tag| {
        let picked = tag.clone();
        let chip = Chip::new(tag.clone()).key(format!("suggest-{tag}")).size(ChipSize::Sm).icon(&icons::PLUS);
        let add = move |s: &mut App| {
            let tags = form(s).tags.iter().cloned().chain([picked.clone()]).collect();
            change_tags(form(s), tags);
        };
        chip.on_press(add).build(look)
    });
    let suggested = row().w_full().flex_wrap().gap(px(look, "--iro-space-1")).label("Tags in use").children(suggested);
    let error = form_now.error.as_ref().map(|e| Notice::new(e).tone(NoticeTone::Danger).build(look).w_full());
    let create = Button::new("Create .workstation").key("register-save").variant(Variant::Primary);
    let cancel = Button::new("Cancel").key("register-cancel").variant(Variant::Ghost);
    let buttons = row()
        .gap(px(look, "--iro-space-2"))
        .child(create.loading(form_now.saving).on_press(save).build(look))
        .child(cancel.on_press(|s: &mut App| s.projects.register = None).build(look));

    let name = field("Name", "", "name", &form_now.name, |form| &mut form.name);
    let about = "One sentence: what it is.";
    let description = field("Description", about, "description", &form_now.description, |form| &mut form.description);
    let guessed = "Comma-separated, guessed from its files.";
    let stack = field("Stack", guessed, "stack", &form_now.stack, |form| &mut form.stack);
    let who = "GitHub owner, \"local\", or empty for plain folders.";
    let owner = field("Owner", who, "owner", &form_now.owner, |form| &mut form.owner);
    let inside = col()
        .w_full()
        .gap(gap)
        .child(half(name, half(kind, status)))
        .child(description.w_full())
        .child(half(stack, owner))
        .child(col().w_full().gap(px(look, "--iro-space-2")).child(tags.w_full()).child(suggested))
        .children(error)
        .child(buttons);
    let side = px(look, "--iro-space-2");
    Panel::new().build(look, |_| inside).mx(side).mt(side).mb(gap).key("register")
}

#[cfg(test)]
mod tests {
    use iro_ui::rune::{Env, Key, KeyEvent, Mods, Runtime};

    use super::*;
    use crate::fake;

    const PATH: &str = "tools/rename/";
    const FIELDS: [&str; 4] = ["register-name", "register-description", "register-stack", "register-owner"];

    fn window() -> Runtime<App> {
        let mut s = fake::app();
        s.projects.root = Some("C:/path/to/WORKSTATION".into());
        open(&mut s, PATH);
        let mut rt = Runtime::new(s, crate::shell::view, (1200.0, 1400.0), Env::new(false, 1.0));
        rt.poll = Some(crate::app::poll);
        (0..40).for_each(|_| _ = rt.frame(0.05));
        rt
    }

    fn press(rt: &mut Runtime<App>, key: Key) {
        rt.key(KeyEvent { key, mods: Mods::default() });
        rt.frame(0.1);
    }

    #[test]
    fn leaving_a_field_saves_nothing() {
        for (i, field) in FIELDS.into_iter().enumerate() {
            let mut rt = window();
            rt.click(field);
            rt.frame(0.1);
            press(&mut rt, Key::Tab);
            assert!(!form(&mut rt.state).saving, "Tab out of {field} saves");
            rt.click(field);
            rt.click(FIELDS[(i + 1) % FIELDS.len()]);
            assert!(!form(&mut rt.state).saving, "a click out of {field} saves");
        }
    }

    #[test]
    fn enter_saves_from_every_field_and_a_refused_form_says_why() {
        for field in FIELDS {
            let mut rt = window();
            rt.click(field);
            rt.frame(0.1);
            press(&mut rt, Key::Enter);
            assert!(form(&mut rt.state).saving, "Enter in {field} saves");
            rt.update(|s, _| saved(s, PATH, Err("The name is missing.".into())));
            rt.frame(0.1);
            assert!(!form(&mut rt.state).saving && rt.elements().iter().any(|e| says(e.text.as_deref())), "{field}");
            press(&mut rt, Key::Enter);
            assert!(form(&mut rt.state).saving, "the focus stays in {field}, so Enter tries again");
        }
    }

    fn says(text: Option<&str>) -> bool {
        text == Some("The name is missing.")
    }
}
