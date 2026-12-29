//! Badges: a project's status with a dot in its color, its repo's branch, and its uncommitted changes and unpushed commits
//! as numbers.

// ── Imports ───────────────────────────────
use iro_ui::paint::{Looks, decorate};
use iro_ui::rune::{Color, El, Icon, el, row, text};
use iro_ui::{Glyph, Node, Within, icons, tooltip};
use workstation_core::git::Status;

use super::fields::status_color;
use crate::theme::{color, face, plain, px, styled, words};

// ── Constants ─────────────────────────────
/// The room of one git number, so the same one is in the same place in every row.
const COUNT: f32 = 48.0;

// ── Private helpers ───────────────────────
/// A dot in a status's color.
pub fn dot(fill: Color) -> El {
    el().w(6.0).h(6.0).radius(3.0).fill(fill)
}

// ── Public API ────────────────────────────
/// A status with a dot in its color; on-hold and unknown statuses have only the dot's room.
pub fn status(within: &impl Within, status: &str) -> El {
    let mark = status_color(status).map_or(el().w(6.0), |token| dot(color(within, token)));
    let name = words(within, status, "--iro-text-xs", "--iro-fg-2").truncate();
    row().gap(px(within, "--iro-space-2")).items_center().min_w(0.0).child(mark).child(name)
}

/// The branch checked out, as a badge.
// iro-ui's Badge in the font of code, which its own can't take.
pub fn branch(within: &impl Within, name: &str) -> El {
    let icon = Node::new(&["svg", "iro-icon", "iro-glyph"]);
    let node = Node::new(&["span", "iro-badge"]).attr("data-tone", Some("neutral")).has(icon);
    let l = Looks::of(within.computed(), styled(node, &[("font-family", "var(--iro-font-mono)")]));
    let icon = Glyph::new(&icons::BRANCH).size(12.0).build(&l.rest);
    tooltip(decorate(row(), &l).child(icon).child(plain(&l.rest, name)), "Branch")
}

/// The branch checked out, quiet enough for every row.
pub fn quiet_branch(within: &impl Within, name: &str) -> El {
    let mono = face(within, &[("font-family", "var(--iro-font-mono)"), ("font-size", "var(--iro-text-xs)")]);
    let tone = color(within, "--iro-fg-4");
    let icon = iro_ui::rune::icon(&icons::BRANCH, 12.0).color(tone);
    let name = text(name.to_string()).font(mono).color(tone).truncate().shrink();
    let branch = row().gap(px(within, "--iro-space-1")).items_center().min_w(0.0).shrink();
    tooltip(branch.child(icon).child(name), "Branch")
}

/// How many uncommitted changes and unpushed commits git counts, each with its icon and in a place of its own.
pub fn git(within: &impl Within, git: &Status) -> [El; 2] {
    let count = |n: usize, what: &str, mark: &'static Icon, tone: &str| {
        let place = row().w(COUNT);
        if n == 0 {
            return place;
        }
        let mark = iro_ui::rune::icon(mark, 12.0).color(color(within, tone));
        let number = words(within, n.to_string(), "--iro-text-xs", "--iro-fg-2");
        let count = row().gap(px(within, "--iro-space-1")).items_center().child(mark).child(number);
        place.child(tooltip(count, format!("{n} {what}{}", if n == 1 { "" } else { "s" })))
    };
    [
        count(git.uncommitted, "uncommitted change", &icons::PENCIL, "--iro-warning"),
        count(git.unpushed.unwrap_or(0), "unpushed commit", &icons::ARROW_UP, "--iro-info"),
    ]
}

/// Badges and words side by side, cut off where their cell ends.
pub fn cell(within: &impl Within, parts: impl IntoIterator<Item = El>) -> El {
    row().gap(px(within, "--iro-space-2")).items_center().min_w(0.0).clip_x().children(parts)
}
