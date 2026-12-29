//! Problems: what's wrong with a project's `.workstation`: a badge on its row, and the dialog it opens, with each problem
//! and a button for the file. The dialog follows the file: once it's right, it's gone.

// ── Imports ───────────────────────────────
use iro_ui::rune::{El, col, row, text};
use iro_ui::style::Look;
use iro_ui::{Badge, BadgeTone, Button, Dialog, ScrollArea, Variant, headless, icons};
use workstation_core::scan::{FILE_NAME, Project};

use super::open_file;
use crate::app::App;
use crate::theme::{color, face, px, words};

// ── Private helpers ───────────────────────
fn close(s: &mut App) {
    s.projects.problems_of = None;
}

/// A problem, its place in the file in front of it in the font of code: `App, M2 List`, then what's wrong there.
fn line(look: &Look, problem: &str) -> El {
    let (at, what) = problem.rsplit_once(": ").unwrap_or(("", problem));
    let mono = face(look, &[("font-family", "var(--iro-font-mono)"), ("font-size", "var(--iro-text-xs)")]);
    let at = (!at.is_empty()).then(|| text(at.to_string()).font(mono).color(color(look, "--iro-fg-3")).wrap());
    let mut start = what.chars();
    let what: String = start.next().into_iter().flat_map(char::to_uppercase).chain(start).collect();
    col().w_full().gap(2.0).children(at).child(words(look, what, "--iro-text-sm", "--iro-fg").wrap())
}

// ── Public API ────────────────────────────
pub fn open(s: &mut App, path: String) {
    s.projects.problems_of = Some(path);
}

/// The badge on the row of a project whose file isn't right.
pub fn badge(look: &Look, p: &Project) -> Option<El> {
    if p.problems.is_empty() {
        return None;
    }
    let path = p.path.clone();
    let badge = Badge::new("Config incorrect").tone(BadgeTone::Danger).build(look).key(format!("{path}-problems"));
    let badge = headless::Button::new(badge.focus_ring(2.0, 1.0, color(look, "--iro-focus")));
    let label = format!("{}: config incorrect, show what's wrong", p.name);
    Some(badge.label(label).on_press(move |s: &mut App| open(s, path.clone())).build())
}

pub fn view(s: &App, look: &Look, layer: &mut Vec<El>) {
    let project = s.projects.problems_of.as_ref().and_then(|path| s.projects.find(path));
    let Some(p) = project.filter(|p| !p.problems.is_empty()) else { return };
    let gap = px(look, "--iro-space-3");
    let body = |_: &std::rc::Rc<iro_ui::Computed>| {
        let intro = format!("{}{FILE_NAME} isn't in the form the app reads, so its plan doesn't show.", p.path);
        let edge = color(look, "--iro-line");
        let lines = p.problems.iter().map(|problem| {
            col().w_full().py(gap).border_sides([1.0, 0.0, 0.0, 0.0], edge).border_layout().child(line(look, problem))
        });
        let list = ScrollArea::new("problems-list").fade(true).max_height(360.0).label("What's wrong");
        let list = list.build(look, |_| col().w_full().children(lines)).w_full();
        col().w_full().gap(gap).child(words(look, intro, "--iro-text-sm", "--iro-fg-2").wrap()).child(list)
    };
    let path = p.path.clone();
    Dialog::new("problems", true)
        .title(format!("{}: config incorrect", p.name))
        .width(520.0)
        .body(body)
        .footer(|c| {
            let shut = Button::new("Close").key("problems-close").variant(Variant::Ghost).on_press(close);
            let open = Button::new("Open file").key("problems-open").icon(&icons::EXTERNAL_LINK);
            let open = open.variant(Variant::Primary).on_press(move |s: &mut App| open_file(s, path.clone()));
            row().gap(px(look, "--iro-space-2")).child(shut.build(c)).child(open.build(c))
        })
        .on_close(close)
        .build(look, layer);
}
