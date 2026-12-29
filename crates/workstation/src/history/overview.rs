//! Overview: the inside of the git overview: the branch and its upstream, what's unpushed or behind, the uncommitted
//! files with their diffs, and the commits.

// ── Imports ───────────────────────────────
use iro_ui::paint::{Looks, anim, decorate, ink, transition};
use iro_ui::rune::{El, Transition, col, icon, row, text};
use iro_ui::style::Look;
use iro_ui::{
    Badge, BadgeTone, Button, IconButton, IconSize, Node, Notice, NoticeTone, SectionTitle, Size, Spinner, Variant,
    headless, icons,
};
use workstation_core::git::{Change, FileDiff, Overview};

use super::diff::change_label;
use super::{PAGE, State, commits, diff_view, more_commits, more_files, refresh};
use crate::app::App;
use crate::motion;
use crate::panels;
use crate::projects::{self, badges};
use crate::theme::{color, face, px, styled, words};

// ── Private helpers ───────────────────────
/// The "Load more" button's words for `left` more items.
fn more_label(left: usize) -> String {
    if left > PAGE { format!("Load {PAGE} more ({left} left)") } else { format!("Load the last {left}") }
}

/// The button for `left` more items; while they load, a spinner turns in its place.
// shortcut: iro-ui's own loading button stretches its spinner out of its words as it starts, and gets wider. Use that once
// it keeps the two apart.
fn more(look: &Look, key: &str, left: usize, loading: bool, press: fn(&mut App)) -> El {
    let button = Button::new(more_label(left)).key(key).size(Size::Sm).variant(Variant::Ghost);
    let button = button.on_press(press).build(look);
    let spinner = loading.then(|| {
        let middle = row().center().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).key("spinner");
        middle.transition(Transition::opacity()).child(Spinner::new().label("Loading more").build(look))
    });
    let shown = if loading { 0.0 } else { 1.0 };
    let button = col().opacity(shown).opacity_motion(motion::curve(look, "--iro-dur")).child(button);
    // Another one takes its place under what came, rather than flying there.
    motion::page(look, format!("{key}-{left}"), row().child(button).children(spinner))
}

/// A path in the mono font; a long one keeps its end.
fn path(look: &Look, path: &str, size: &str, tone: &str) -> El {
    let size = format!("var({size})");
    let font = face(look, &[("font-family", "var(--iro-font-mono)"), ("font-size", &size)]);
    text(path.to_string()).font(font).color(color(look, tone)).truncate_head().shrink()
}

/// A file's chevron, pointing down when shut and up when open.
fn chevron(trigger: &Looks, open: bool) -> El {
    let g = trigger.part(Node::new(&["svg", "iro-icon", "iro-glyph"]));
    let pad = g.rest.length("padding-left", 0.0).unwrap_or(0.0);
    let size = g.rest.length("width", 0.0).unwrap_or(16.0) - 2.0 * pad;
    decorate(row(), &g)
        .center()
        .child(icon(&icons::CHEVRON_DOWN, size).color(ink(&g.rest, "color")))
        .rotate(if open { std::f32::consts::PI } else { 0.0 })
        .rotate_motion(anim(transition(&g.rest, "transform")))
        .a11y_hidden()
}

/// One uncommitted file: its state, path and line counts, opening to its diff.
// shortcut: iro-ui's Accordion built again, as its titles and bodies take plain text only.
fn file(s: &App, panel: &State, change: &Change, look: &Look, (i, n): (usize, usize)) -> El {
    let open = panel.open.contains(&change.path);
    let diff = panel.diffs.get(&change.path);
    let item = Node::new(&["div", "iro-accordion-item"]).nth(i, n).flag("data-open", open);
    let list = Looks::of(look.root(), Node::new(&["div", "iro-accordion"]));
    let item = list.part(item);
    let trigger = Node::new(&["button", "iro-accordion-trigger"]).flag("data-panel-open", open);
    let low = [("min-height", "0"), ("padding-block", "var(--iro-space-2)"), ("font-weight", "400")];
    let t = Looks::of(&item.rest, styled(trigger, &low));

    let label = words(look, change_label(&change.code), "--iro-text-xs", "--iro-warning");
    let mut title = row()
        .grow(1.0)
        .flex_basis(0.0)
        .min_w(0.0)
        .gap(px(look, "--iro-space-3"))
        .items_center()
        .child(row().w(96.0).child(label))
        .child(row().grow(1.0).flex_basis(0.0).min_w(0.0).child(path(look, &change.path, "--iro-text-sm", "--iro-fg")));
    if let Some(FileDiff { added: Some(added), removed: Some(removed), .. }) = diff {
        let count = |s: String, tone| words(look, s, "--iro-text-xs", tone);
        title = title.child(
            row()
                .gap(px(look, "--iro-space-1"))
                .child(count(format!("+{added}"), "--iro-success"))
                .child(count(format!("−{removed}"), "--iro-danger")),
        );
    }
    let face = decorate(row(), &t).w_full().child(title).child(chevron(&t, open));
    let toggled = change.path.clone();
    let mut section = headless::Disclosure::new(format!("change-{}", change.path), open)
        .label(format!("{} {}", change_label(&change.code), change.path))
        .trigger(face)
        .on_toggle(move |s: &mut App| {
            let Some(panel) = &mut s.history else { return };
            if panel.open.contains(&toggled) {
                panel.open.retain(|path| *path != toggled);
            } else {
                panel.open.push(toggled.clone());
            }
        });
    if open {
        let body =
            item.part(Node::new(&["div", "iro-accordion-panel"])).part(Node::new(&["div", "iro-accordion-body"]));
        section =
            section.content(decorate(col(), &body).w_full().child(diff_view::view(&s.copies, change, diff, look)));
    }
    let (trigger, content) = section.build_parts();
    let changes = motion::fold(look, "changes", content);
    decorate(col(), &item).w_full().child(trigger).child(changes).key(change.path.clone())
}

fn branch(overview: &Overview, look: &Look) -> El {
    let tracks = match &overview.upstream {
        Some(upstream) => format!("tracks {upstream}"),
        None => "tracks no remote branch".into(),
    };
    let badge = |tone, words: String| Badge::new(words).tone(tone).build(look);
    let unpushed = (overview.unpushed > 0).then(|| badge(BadgeTone::Info, format!("{} unpushed", overview.unpushed)));
    let behind = overview.behind.filter(|n| *n > 0);
    let behind = behind.map(|n| badge(BadgeTone::Accent, format!("{n} behind (as of the last fetch)")));
    let gap = px(look, "--iro-space-2");
    row()
        .w_full()
        .flex_wrap()
        .gap(gap)
        .items_center()
        .label("Branch")
        .child(badges::branch(look, &overview.branch))
        .child(words(look, tracks, "--iro-text-xs", "--iro-fg-3"))
        .children(unpushed)
        .children(behind)
}

fn section(look: &Look, title: String, content: Vec<El>) -> El {
    col()
        .w_full()
        .gap(px(look, "--iro-space-2"))
        .items_start()
        .child(SectionTitle::new(title.clone()).build(look))
        .children(content)
        .key(title.split(' ').next().unwrap_or_default().to_string())
}

fn inside(s: &App, panel: &State, look: &Look) -> El {
    let again = Button::new("Refresh").key("history-refresh").icon(&icons::REFRESH).size(Size::Sm);
    let again = again.variant(Variant::Ghost).on_press(refresh).build(look);
    let head = row()
        .w_full()
        .gap(px(look, "--iro-space-3"))
        .items_center()
        .justify_between()
        .child(path(look, &panel.path, "--iro-text-xs", "--iro-fg-3").selectable(true))
        .child(again);
    let mut page = col().gap(px(look, "--iro-space-5")).child(head);
    if let Some(error) = &panel.error {
        page = page.child(Notice::new(error).tone(NoticeTone::Danger).build(look).w_full());
    }

    let no_changes = panel.overview.as_ref().is_some_and(|o| o.changes.is_empty());
    let complete = panel.commits.is_some() && (no_changes || !panel.diffs.is_empty());
    let Some(overview) = panel.overview.as_ref().filter(|_| complete || panel.late) else {
        // The spinner shows only for a repo that takes a while.
        let wait = || Spinner::new().label("Reading the repo").build(look).enter_delay(0.3).key("history-wait");
        return page.children(panel.error.is_none().then(wait));
    };

    page = page.child(branch(overview, look));
    // Each section shows only when it has something in it.
    if !overview.changes.is_empty() {
        let shown = overview.changes.len().min(panel.shown);
        let files = overview.changes[..shown].iter().enumerate();
        let files = files.map(|(i, change)| file(s, panel, change, look, (i, shown)));
        let mut content = vec![col().w_full().children(files.collect::<Vec<_>>())];
        if overview.changes.len() > shown {
            content.push(more(look, "more-files", overview.changes.len() - shown, false, more_files));
        }
        page = page.child(section(look, format!("Uncommitted ({})", overview.changes.len()), content));
    }
    if overview.commits > 0 {
        let mut content = match &panel.commits {
            Some(found) => vec![commits::view(found, look)],
            None => vec![Spinner::new().label("Reading the commits").build(look)],
        };
        let have = panel.commits.as_ref().map(Vec::len);
        if let Some(have) = have.filter(|have| *have < overview.commits) {
            content.push(more(look, "more-commits", overview.commits - have, panel.loading_commits, more_commits));
        }
        page = page.child(section(look, format!("Commits ({})", overview.commits), content));
    }
    page
}

// ── Public API ────────────────────────────
/// Draws the panel while it's open; its header opens the repo's folder and page.
pub fn view(s: &App, look: &Look, layer: &mut Vec<El>) {
    let Some(panel) = &s.history else { return };
    let page = s.projects.git.get(&panel.path).is_some_and(|git| git.owner.is_some());
    let actions = |c: &std::rc::Rc<iro_ui::Computed>| {
        let folder = panel.path.clone();
        let open = IconButton::new(&icons::FOLDER_OPEN, "Open folder").key("history-folder").size(IconSize::Sm);
        let open = open.on_press(move |s: &mut App| projects::open_folder(s, folder.clone())).build(c);
        let site = page.then(|| {
            let path = panel.path.clone();
            let site = IconButton::new(&icons::EXTERNAL_LINK, "Open in browser").key("history-page").size(IconSize::Sm);
            site.on_press(move |s: &mut App| projects::open_page(s, path.clone())).build(c)
        });
        std::iter::once(open).chain(site).collect()
    };
    let body = inside(s, panel, look);
    panels::build(s, look, panels::Panel::History, &panel.name, actions, body, layer);
}

#[cfg(test)]
mod tests {
    use iro_ui::rune::{Env, Runtime};
    use workstation_core::git::Commit;

    use super::super::add_commits;
    use super::*;
    use crate::{fake, shell};

    #[test]
    fn the_last_commits_marker_holds_still_as_more_come() {
        let mut rt = Runtime::new(fake::overview(), shell::view, (1200.0, 780.0), Env::new(false, 1.0));
        (0..60).for_each(|i| _ = rt.frame(f64::from(i) / 20.0));
        let marker = |rt: &Runtime<App>| rt.find(&format!("{:040}/marker", 19)).expect("the last commit's marker").0;
        let before = marker(&rt);
        let more = rt.state.history.as_ref().and_then(|panel| panel.commits.clone()).expect("commits");
        let more = more.into_iter().map(|commit| Commit { hash: format!("next {}", commit.hash), ..commit }).collect();
        rt.update(|s, tx| {
            tx.animated();
            add_commits(s, more);
        });
        for i in 0..30 {
            rt.frame(3.0 + f64::from(i) / 60.0);
            assert!((marker(&rt) - before).abs() < 0.5, "it's stretched to {}", marker(&rt));
        }
    }

    #[test]
    fn the_button_says_how_many_come_next() {
        assert_eq!(more_label(4), "Load the last 4");
        assert_eq!(more_label(20), "Load the last 20");
        assert_eq!(more_label(25), "Load 20 more (25 left)");
    }
}
