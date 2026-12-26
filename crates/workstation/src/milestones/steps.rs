//! Steps: every milestone of a plan in order: done ones checked, the current one flagged, the rest numbered. A milestone
//! split into steps shows how many are done and folds out to them.

// ── Imports ───────────────────────────────
use iro_ui::paint::{Looks, anim, decorate, transition};
use iro_ui::rune::{El, col, el, icon, row, text};
use iro_ui::style::Look;
use iro_ui::{Badge, BadgeTone, Glyph, Node, headless, icons};
use workstation_core::scan::Milestone;

use super::State;
use super::plan::Track;
use crate::app::App;
use crate::theme::{color, face, plain, px, styled, words};

// ── Constants ─────────────────────────────
/// The icons' column.
const MARK: f32 = 18.0;

// ── Types ─────────────────────────────────
#[derive(Clone, Copy, PartialEq)]
enum At {
    Done,
    Current,
    Waiting,
}

/// One milestone or step.
struct Line<'a> {
    name: &'a str,
    about: Option<&'a str>,
    at: At,
    /// What a waiting one shows where the others have their icon.
    mark: El,
    end: Option<El>,
    /// Lower, for a step.
    step: bool,
    /// Its steps show, or fold away; `None` when it has none.
    open: Option<bool>,
}

// ── Private helpers ───────────────────────
// shortcut: iro-ui's ListItem built again: its chevron can't go to the end, nor its title take another color.
impl Line<'_> {
    fn build(self, look: &Look) -> El {
        let button = self.open.is_some();
        let main = Node::new(&[if button { "button" } else { "div" }, "iro-list-item-main"]);
        let node = Node::new(&["div", "iro-list-item"]).flag("data-wrap", true);
        let main = if self.step {
            styled(main, &[("min-height", "0"), ("padding-block", "var(--iro-space-1)")])
        } else {
            main
        };
        let l = Looks::of(look.root(), node);
        let m = l.part(main);
        let (mark, title_color) = match self.at {
            At::Done => (glyph(look, &icons::CHECK_CIRCLE, "--iro-success"), "--iro-fg-3"),
            At::Current => (glyph(look, &icons::FLAG, "--iro-accent-ink"), "--iro-fg"),
            At::Waiting => (self.mark, "--iro-fg"),
        };
        let part = m.part(Node::new(&["span", "iro-list-item-text"]));
        let title = part.part(Node::new(&["span", "iro-list-item-title"]));
        let about = part.part(Node::new(&["span", "iro-list-item-description"]));
        let title_line = iro_ui::paint::font(&title.rest);
        let mut column =
            col().grow(1.0).flex_basis(0.0).min_w(0.0).gap(part.rest.length("row-gap", 0.0).unwrap_or(0.0));
        column = column.child(text(self.name.to_string()).font(title_line).color(color(look, title_color)).wrap());
        if let Some(line) = self.about {
            column = column.child(plain(&about.rest, line).wrap());
        }
        let first = title_line.line_height.max(MARK);
        let mut content =
            decorate(row(), &m).items_start().child(row().w(MARK).h(first).center().child(mark)).child(column);
        if let Some(end) = self.end {
            content = content.child(row().h(first).items_center().child(end));
        }
        if let Some(open) = self.open {
            let c = m.part(Node::new(&["span", "iro-list-item-chevron"]).flag("data-open", open));
            let chevron = icon(&icons::CHEVRON_RIGHT, c.rest.font_size())
                .color(color(look, "--iro-fg-3"))
                .rotate(if open { std::f32::consts::FRAC_PI_2 } else { 0.0 })
                .rotate_motion(anim(transition(&c.rest, "rotate")))
                .a11y_hidden();
            content = content.child(row().h(first).items_center().child(chevron));
        }
        // What's being worked on: the step when its milestone is split, otherwise the milestone.
        if self.at == At::Current && !button {
            content = content.fill(color(look, "--iro-accent-soft")).radius(px(look, "--iro-radius-md"));
        }
        content
    }
}

fn glyph(look: &Look, icon: &'static iro_ui::rune::Icon, tone: &str) -> El {
    Glyph::new(icon).size(MARK).build(look).color(color(look, tone))
}

fn now(look: &Look) -> El {
    Badge::new("now").tone(BadgeTone::Accent).build(look)
}

/// A milestone, with its steps under it when it has some.
fn milestone(panel: &State, track: &str, m: &Milestone, i: usize, at: At, look: &Look) -> El {
    let number = text((i + 1).to_string())
        .font(face(look, &[("font-size", "var(--iro-text-xs)")]))
        .color(color(look, "--iro-fg-4"));
    let mut line =
        Line { name: &m.name, about: m.description.as_deref(), at, mark: number, end: None, step: false, open: None };
    // Out to the left by the rows' own inset, so their icons start with the heading and the lines.
    let out = -px(look, "--iro-space-3");
    if m.steps.is_empty() {
        line.end = (at == At::Current).then(|| now(look));
        return col().w_full().child(col().ml(out).child(line.build(look)));
    }

    let key = (track.to_string(), i);
    let open = (at != At::Done) != panel.flipped.contains(&key);
    let done = m.steps.iter().filter(|step| step.done).count();
    line.end = Some(words(look, format!("{done} of {}", m.steps.len()), "--iro-text-xs", "--iro-fg-3"));
    line.open = Some(open);
    let face = line.build(look).radius(px(look, "--iro-radius-md")).hover_fill(color(look, "--iro-hover"));
    let toggle = move |s: &mut App| {
        let Some(panel) = &mut s.milestones else { return };
        if !panel.flipped.remove(&key) {
            panel.flipped.insert(key.clone());
        }
    };
    let mut section = headless::Disclosure::new(format!("steps-{track}-{i}"), open)
        .label(m.name.clone())
        .trigger(face)
        .on_toggle(toggle);
    if open {
        let current = if at == At::Current { m.steps.iter().position(|step| !step.done) } else { None };
        let rows = m.steps.iter().enumerate().map(|(n, step)| {
            let at = match step.done {
                true => At::Done,
                false if current == Some(n) => At::Current,
                false => At::Waiting,
            };
            let line = Line {
                name: &step.name,
                about: step.description.as_deref(),
                at,
                mark: el().w(6.0).h(6.0).radius(3.0).fill(color(look, "--iro-line-strong")),
                end: (at == At::Current).then(|| now(look)),
                step: true,
                open: None,
            };
            col().ml(out).child(line.build(look))
        });
        // A milestone's steps start where its name does, close together, with no lines between them.
        let inset = MARK + px(look, "--iro-space-3") + 2.0;
        let list = col().w_full().pl(inset).pb(px(look, "--iro-space-3")).children(rows.collect::<Vec<_>>());
        section = section.content(list);
    }
    let (trigger, steps) = section.build_parts();
    col().w_full().child(col().ml(out).child(trigger)).children(steps)
}

// ── Public API ────────────────────────────
/// The plan's milestones.
pub fn view(panel: &State, track: &Track, look: &Look) -> El {
    let current = track.progress.as_ref().map(|progress| progress.index);
    let name = track.name.unwrap_or_default();
    let rows = track.milestones.iter().enumerate().map(|(i, m)| {
        let at = match m.done {
            true => At::Done,
            false if current == Some(i) => At::Current,
            false => At::Waiting,
        };
        let line = if i > 0 { 1.0 } else { 0.0 };
        let row = milestone(panel, name, m, i, at, look);
        row.border_sides([line, 0.0, 0.0, 0.0], color(look, "--iro-line")).border_layout().key(format!("{name}-{i}"))
    });
    col().w_full().role("list").children(rows.collect::<Vec<_>>())
}
