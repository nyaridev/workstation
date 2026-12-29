//! Steps: every milestone of a plan in order: done ones checked, the current one flagged, the rest numbered, each with a
//! progress bar of its own. A milestone split into steps shows how many are done and folds out to them.

// ── Imports ───────────────────────────────
use iro_ui::paint::{Looks, anim, decorate, transition};
use iro_ui::rune::{El, col, el, icon, row, text};
use iro_ui::style::Look;
use iro_ui::{Badge, BadgeTone, Glyph, Node, ProgressBar, ProgressTone, headless, icons};
use workstation_core::scan::{Milestone, Track};

use super::State;
use super::plan::{count_of, progress_of};
use crate::app::App;
use crate::motion;
use crate::theme::{color, face, plain, px, styled, words};

// ── Constants ─────────────────────────────
/// The icons' column.
const MARK: f32 = 18.0;
/// This many done milestones fold into one line; fewer take no more room than it would.
const FOLD_FROM: usize = 2;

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
    /// How much of it is done, from 0 to 1; a step has no bar.
    done: Option<f32>,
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
        let first = title_line.line_height.max(MARK);
        let mut column =
            col().grow(1.0).flex_basis(0.0).min_w(0.0).gap(part.rest.length("row-gap", 0.0).unwrap_or(0.0));
        // The count and the chevron are on the name's line, so every milestone's bar is as wide.
        let name = text(self.name.to_string()).font(title_line).color(color(look, title_color)).wrap();
        let mut head = row().w_full().gap(px(look, "--iro-space-3")).items_start();
        head = head.child(col().grow(1.0).flex_basis(0.0).min_w(0.0).child(name));
        if let Some(end) = self.end {
            head = head.child(row().h(first).items_center().child(end));
        }
        if let Some(open) = self.open {
            let c = m.part(Node::new(&["span", "iro-list-item-chevron"]).flag("data-open", open));
            let chevron = icon(&icons::CHEVRON_RIGHT, c.rest.font_size())
                .color(color(look, "--iro-fg-3"))
                .rotate(if open { std::f32::consts::FRAC_PI_2 } else { 0.0 })
                .rotate_motion(anim(transition(&c.rest, "rotate")))
                .a11y_hidden();
            head = head.child(row().h(first).items_center().child(chevron));
        }
        column = column.child(head);
        if let Some(line) = self.about {
            column = column.child(plain(&about.rest, line).wrap());
        }
        if let Some(done) = self.done {
            let tone = if self.at == At::Done { ProgressTone::Success } else { ProgressTone::Accent };
            let bar = ProgressBar::new(Some(done)).small(true).tone(tone).label(format!("{} done", self.name));
            column = column.child(bar.build(look).w_full().mt(px(look, "--iro-space-1")));
        }
        let mut content =
            decorate(row(), &m).items_start().child(row().w(MARK).h(first).center().child(mark)).child(column);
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
    let (done, total) = count_of(std::slice::from_ref(m));
    let mut line = Line {
        name: &m.name,
        about: m.description.as_deref(),
        at,
        mark: number,
        end: None,
        done: Some(done as f32 / total as f32),
        step: false,
        open: None,
    };
    // Out to the left by the rows' own inset, so their icons start with the heading and the lines.
    let out = -px(look, "--iro-space-3");
    if m.steps.is_empty() {
        line.end = (at == At::Current).then(|| now(look));
        return col().w_full().child(col().ml(out).child(line.build(look)));
    }

    let key = (track.to_string(), i);
    let open = (at == At::Current) != panel.flipped.contains(&key);
    line.end = Some(words(look, format!("{done} of {total}"), "--iro-text-xs", "--iro-fg-3"));
    line.open = Some(open);
    let face = line.build(look).radius(px(look, "--iro-radius-md")).hover_fill(color(look, "--iro-hover"));
    let toggle = move |s: &mut App| {
        let Some(panel) = &mut s.milestones else { return };
        if !panel.flipped.remove(&key) {
            panel.flipped.insert(key.clone());
        }
    };
    let section = headless::Disclosure::new(format!("steps-{track}-{i}"), open)
        .label(m.name.clone())
        .trigger(face)
        .on_toggle(toggle);
    let list = open.then(|| {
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
                done: None,
                step: true,
                open: None,
            };
            col().ml(out).child(line.build(look))
        });
        // A milestone's steps start where its name does, close together, with no lines between them.
        let inset = MARK + px(look, "--iro-space-3") + 2.0;
        col().w_full().pl(inset).pb(px(look, "--iro-space-3")).children(rows.collect::<Vec<_>>())
    });
    let steps = motion::fold(look, format!("steps-{track}-{i}-fold"), list);
    let (trigger, _) = section.build_parts();
    col().w_full().child(col().ml(out).child(trigger)).child(steps)
}

/// The line the done milestones fold into: how many there are.
fn done_line(track: &str, done: usize, open: bool, look: &Look) -> El {
    let name = format!("{done} done");
    let line = Line {
        name: &name,
        about: None,
        at: At::Done,
        mark: el(),
        end: None,
        done: None,
        step: false,
        open: Some(open),
    };
    let face = line.build(look).radius(px(look, "--iro-radius-md")).hover_fill(color(look, "--iro-hover"));
    let of = track.to_string();
    let toggle = move |s: &mut App| {
        let Some(panel) = &mut s.milestones else { return };
        if !panel.done.remove(&of) {
            panel.done.insert(of.clone());
        }
    };
    let section = headless::Disclosure::new(format!("done-{track}"), open)
        .label(format!("{done} done milestones"))
        .trigger(face)
        .on_toggle(toggle);
    let (trigger, _) = section.build_parts();
    col().w_full().child(col().ml(-px(look, "--iro-space-3")).child(trigger))
}

// ── Public API ────────────────────────────
/// The plan's milestones; while something is left to do, the done ones are folded into one line over the rest.
pub fn view(panel: &State, track: &Track, look: &Look) -> El {
    let current = progress_of(track).map(|progress| progress.index);
    let name = track.name.as_str();
    let row = |(i, m): (usize, &Milestone), first: bool| {
        let at = match m.done {
            true => At::Done,
            false if current == Some(i) => At::Current,
            false => At::Waiting,
        };
        let line = if first { 0.0 } else { 1.0 };
        let row = milestone(panel, name, m, i, at, look);
        row.border_sides([line, 0.0, 0.0, 0.0], color(look, "--iro-line")).border_layout().key(format!("{name}-{i}"))
    };
    let all = || track.milestones.iter().enumerate();
    let done = all().filter(|(_, m)| m.done).count();
    let list = col().w_full().role("list");
    if current.is_none() || done < FOLD_FROM {
        return list.children(all().map(|m| row(m, m.0 == 0)).collect::<Vec<_>>());
    }
    let open = panel.done.contains(name);
    let inside = open.then(|| col().w_full().children(all().filter(|(_, m)| m.done).map(|m| row(m, false))));
    list.child(done_line(name, done, open, look))
        .child(motion::fold(look, format!("done-{name}-fold"), inside))
        .children(all().filter(|(_, m)| !m.done).map(|m| row(m, false)).collect::<Vec<_>>())
}
