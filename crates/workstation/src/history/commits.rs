//! Commits: a repo's commits on a line, newest first, the ones not on the remote yet marked.
// shortcut: iro-ui's Timeline built again, as its titles take text only and these end in a badge.

// ── Imports ───────────────────────────────
use iro_ui::paint::{Looks, decorate, font, ink};
use iro_ui::rune::{El, col, el, row};
use iro_ui::style::Look;
use iro_ui::{Animate, Badge, BadgeTone, Node, tooltip};
use workstation_core::git::Commit;

use crate::theme::{plain, px};
use crate::when::{self, Moment};

// ── Private helpers ───────────────────────
fn commit(commit: &Commit, list: &Looks, look: &Look, (i, n): (usize, usize), now: i64) -> El {
    let tone = if commit.unpushed { "info" } else { "neutral" };
    let item = list.part(Node::new(&["li"]).attr("data-tone", Some(tone)).nth(i, n));
    let marker = item.part(Node::new(&["span", "iro-timeline-marker"]));
    let dot = marker.rest.child(marker.rest.node().pseudo("before"));
    let dot = decorate(el(), &Looks::of(&marker.rest, dot.node().clone()));
    let mut event = decorate(row(), &item).w_full().items_start().role("listitem");
    // The line from this marker's middle to the next one's, behind both.
    let line = item.rest.child(item.rest.node().pseudo("before"));
    if line.is("position", "absolute") {
        let at = |side: &str| line.length(side, 0.0);
        let fill = el().w(at("width").unwrap_or(1.0)).fill(ink(&line, "background-color"));
        // Keyed, as are the two beside it: the last commit has no line, and gets one as more come under it. Rune would
        // take the marker for it then, and stretch the marker from what comes after that.
        event = event.child(fill.pin(at("left"), at("top"), None, at("bottom")).key("line"));
    }
    event = event.child(decorate(row(), &marker).center().a11y_hidden().child(dot).key("marker"));

    let body = item.part(Node::new(&["div", "iro-timeline-body"]));
    let head = body.part(Node::new(&["div", "iro-timeline-head"]));
    let title = head.part(Node::new(&["span", "iro-timeline-title"]));
    let time = head.part(Node::new(&["span", "iro-timeline-time"]));
    let mut subject = row()
        .grow(1.0)
        .flex_basis(0.0)
        .min_w(0.0)
        .flex_wrap()
        .gap(px(look, "--iro-space-1"))
        .items_center()
        .child(plain(&title.rest, commit.subject.as_str()).wrap().selectable(true));
    if commit.unpushed {
        subject = subject.child(Badge::new("unpushed").tone(BadgeTone::Info).build(look));
    }
    let mut line = decorate(row(), &head).w_full().items_baseline().child(subject);
    if let Some(date) = Moment::parse(&commit.date) {
        line = line.child(tooltip(plain(&time.rest, date.ago(now)), date.full()));
    }

    let about = body.part(Node::new(&["div", "iro-timeline-description"]));
    let mono = about.rest.child(Node::new(&["code"]).style("font-family", "var(--iro-font-mono)"));
    let about = row()
        .gap(px(look, "--iro-space-1"))
        .child(plain(&mono, commit.short.as_str()).selectable(true))
        .child(plain(&about.rest, format!("· {}", commit.author)).truncate().shrink());

    // The title's line sits on the marker's middle.
    let marker_height = marker.rest.length("height", 0.0).unwrap_or(28.0);
    let pad = ((marker_height - font(&body.rest).line_height) / 2.0).max(0.0);
    let column = decorate(col(), &body).items_stretch().grow(1.0).flex_basis(0.0).min_w(0.0).pt(pad);
    Animate::FadeUp
        // Each page comes in one after the other from its first commit on.
        .index(i % super::PAGE)
        .build(&list.rest, event.child(column.child(line).child(about).key("about")))
        .key(commit.hash.clone())
}

// ── Public API ────────────────────────────
pub fn view(commits: &[Commit], look: &Look) -> El {
    let list = Looks::of(look.root(), Node::new(&["ol", "iro-timeline"]));
    let now = when::now();
    let rows = commits.iter().enumerate().map(|(i, c)| commit(c, &list, look, (i, commits.len()), now));
    decorate(col(), &list).w_full().items_stretch().role("list").children(rows.collect::<Vec<_>>())
}
