//! Badges: a project's status with a dot in its color, and its repo's branch, uncommitted changes and unpushed commits.

// ── Imports ───────────────────────────────
use iro_ui::paint::{Looks, decorate};
use iro_ui::rune::{Color, El, el, row};
use iro_ui::{Badge, BadgeTone, Glyph, Node, Within, icons, tooltip};
use workstation_core::git::Status;

use super::fields::status_color;
use crate::theme::{color, plain, px, styled};

// ── Private helpers ───────────────────────
// iro-ui's Badge with a mark of the app's own in its icon's place, which its Badge takes only from the icon set.
fn marked(within: &impl Within, label: &str, mono: bool, mark: impl FnOnce(&Looks) -> El) -> El {
    let icon = Node::new(&["svg", "iro-icon", "iro-glyph"]);
    let mut node = Node::new(&["span", "iro-badge"]).attr("data-tone", Some("neutral")).has(icon);
    if mono {
        node = styled(node, &[("font-family", "var(--iro-font-mono)")]);
    }
    let l = Looks::of(within.computed(), node);
    decorate(row(), &l).child(mark(&l)).child(plain(&l.rest, label))
}

/// A dot in a status's color.
pub fn dot(fill: Color) -> El {
    el().w(6.0).h(6.0).radius(3.0).fill(fill)
}

// ── Public API ────────────────────────────
/// A status with a dot in its color; on-hold and unknown statuses have none.
pub fn status(within: &impl Within, status: &str) -> El {
    match status_color(status) {
        Some(token) => marked(within, status, false, |l| dot(color(&l.rest, token))),
        None => Badge::new(status).build(within),
    }
}

/// The branch checked out.
pub fn branch(within: &impl Within, name: &str) -> El {
    let icon = |l: &Looks| Glyph::new(&icons::BRANCH).size(12.0).build(&l.rest);
    tooltip(marked(within, name, true, icon), "Branch")
}

/// What git says, or nothing for projects that aren't repos and hold none. Totals over the repos inside a suite or home
/// come without a branch.
pub fn git(within: &impl Within, git: &Status) -> Vec<El> {
    let branch = (!git.branch.is_empty()).then(|| branch(within, &git.branch));
    let count =
        |n: usize, what: &str, tone| (n > 0).then(|| Badge::new(format!("{n} {what}")).tone(tone).build(within));
    let changed = count(git.uncommitted, "uncommitted", BadgeTone::Warning);
    let unpushed = count(git.unpushed.unwrap_or(0), "unpushed", BadgeTone::Info);
    [branch, changed, unpushed].into_iter().flatten().collect()
}

/// Badges and words side by side, cut off where their cell ends.
pub fn cell(within: &impl Within, parts: impl IntoIterator<Item = El>) -> El {
    row().gap(px(within, "--iro-space-2")).items_center().min_w(0.0).clip_x().children(parts)
}
