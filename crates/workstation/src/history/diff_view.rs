//! Diff view: one uncommitted file's diff as an editor shows it: old and new line numbers, and added and removed lines on
//! tinted rows that run from edge to edge.
// shortcut: iro-ui's CodeBlock built again, as it tints marked lines in one color only.

// ── Imports ───────────────────────────────
use std::collections::HashMap;

use iro_ui::paint::{Looks, decorate, font, ink};
use iro_ui::rune::{Color, El, col, row, text};
use iro_ui::style::Look;
use iro_ui::{CopyButton, CopyState, Node, Spinner};
use workstation_core::git::{Change, FileDiff};

use super::diff::{Kind, Row, rows};
use crate::app::App;
use crate::theme::{color, plain, px, words};

// ── Constants ─────────────────────────────
/// Diffs with more lines than this scroll in a box.
const TALL: usize = 17;
const TALL_HEIGHT: f32 = 360.0;

// ── Types ─────────────────────────────────
/// The copy buttons showing their check, by file.
pub type Copies = HashMap<String, CopyState>;

// ── Private helpers ───────────────────────
/// One line: its numbers, its sign and its text, on its color.
fn line(l: &Looks, look: &Look, r: &Row, digits: usize) -> El {
    let font = font(&l.rest);
    let plain_ink = ink(&l.rest, "color");
    // A mono digit is about 0.6 em wide.
    let ch = font.size * 0.6;
    let cell = |s: String, tone: Color| text(s).font(font).color(tone);
    let pad = px(look, "--iro-space-2");
    let fill = match r.kind {
        Kind::Add => Some("--iro-success-soft"),
        Kind::Del => Some("--iro-danger-soft"),
        Kind::Hunk => Some("--iro-info-soft"),
        Kind::Same | Kind::Note => None,
    };
    let mut line = row().w_full().pl(pad).pr(pad);
    if let Some(fill) = fill {
        line = line.fill(color(look, fill));
    }
    if matches!(r.kind, Kind::Hunk | Kind::Note) {
        // An empty line keeps its height.
        let words = if r.text.is_empty() { "\u{200b}" } else { r.text };
        return line.child(cell(words.into(), color(look, "--iro-fg-3")).nowrap());
    }
    let number = |n: Option<usize>| {
        let n = n.map_or(String::new(), |n| n.to_string());
        row().w(digits as f32 * ch).justify_end().child(cell(n, color(look, "--iro-fg-4"))).a11y_hidden()
    };
    let (sign, tone) = match r.kind {
        Kind::Add => ("+", color(look, "--iro-success")),
        Kind::Del => ("-", color(look, "--iro-danger")),
        _ => ("\u{200b}", plain_ink),
    };
    line.child(number(r.old).mr(pad))
        .child(number(r.new).ml(pad).mr(pad))
        .child(row().w(ch * 2.0).child(cell(sign.into(), tone)))
        .child(cell(r.text.into(), plain_ink).nowrap())
}

fn block(copies: &Copies, path: &str, diff: &str, look: &Look) -> El {
    let rows = rows(diff);
    let most = rows.iter().flat_map(|r| [r.old, r.new]).flatten().max().unwrap_or(0);
    let digits = most.to_string().len();

    let l = Looks::of(look.root(), Node::new(&["figure", "iro-code-block"]));
    let head = l.part(Node::new(&["figcaption", "iro-code-block-head"]));
    let language = head.part(Node::new(&["span", "iro-code-block-language"]));
    let fresh = CopyState::default();
    let state = copies.get(path).unwrap_or(&fresh);
    let copied = path.to_string();
    let copy = CopyButton::new(format!("copy-{path}"), diff, state).label("Copy the diff");
    let copy = copy.on_copy(move |s: &mut App| s.copies.entry(copied.clone()).or_default()).build(&head.rest);
    let bar = decorate(row(), &head)
        .child(decorate(row(), &language).grow(1.0).child(plain(&language.rest, "diff")))
        .child(copy);

    let pre = l.part(Node::new(&["pre", "iro-code-block-pre"]));
    let code = pre.part(Node::new(&["code"])).part(Node::new(&["span", "iro-code-block-line"]));
    let lines = rows.iter().map(|r| line(&code, look, r, digits)).collect::<Vec<_>>();
    // As wide as its longest line, or the box, so every tint reaches both edges.
    let body = col().min_w_frac(1.0).items_stretch().children(lines);
    let mut view = col().w_full().scroll_xy().key(format!("diff-{path}")).focusable(true).label("diff").child(body);
    if rows.len() > TALL {
        view = view.max_h(TALL_HEIGHT);
    }
    let radius = l.rest.length("border-top-left-radius", 0.0).unwrap_or(0.0);
    decorate(col(), &l).w_full().clip_rounded(radius).child(bar.w_full()).child(view)
}

// ── Public API ────────────────────────────
/// The file's hunks, or why there are none; `diff` is `None` while it's being read.
pub fn view(copies: &Copies, change: &Change, diff: Option<&FileDiff>, look: &Look) -> El {
    let Some(diff) = diff else { return Spinner::new().label("Reading the diff").build(look) };
    match &diff.diff {
        Some(diff) => block(copies, &change.path, diff, look),
        None => {
            let why = if change.code == "??" {
                "Not tracked yet, so git has no diff for it."
            } else {
                "No text diff: a binary file."
            };
            words(look, why, "--iro-text-xs", "--iro-fg-3")
        }
    }
}
