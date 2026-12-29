//! List: the projects of the open workstation: the notices, the filters bar, the columns' headings, then a card per kind
//! with a row for each project the filters let through.

// ── Imports ───────────────────────────────
use std::borrow::Cow;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use iro_ui::paint::{Looks, decorate};
use iro_ui::rune::{Color, El, GrowthSpec, Icon, ScrollSpec, Spring, col, el, row};
use iro_ui::style::Look;
use iro_ui::{BannerTone, Button, EmptyState, Glyph, Node, Size, Spinner, icons};
use workstation_core::scan::Project;

use super::filter::{Filters, Group, PINNED, SortBy, group, is_flagged, needs_attention, with_pinned};
use super::line::Columns;
use super::row::Rows;
use super::{clear_filters, filters, pins, reads, set_filters};
use crate::app::App;
use crate::shell::{Notice, center};
use crate::theme::{color, plain, px, words};
use crate::{motion, sizes};

// ── Types ─────────────────────────────────
/// A piece of the list, top to bottom. A card is its title and its rows, each drawing its part of the card's edge, so
/// the whole list is one list of rows and only those near the window are built.
// shortcut: a list of rows in each iro-ui Panel would do without this, but this Rune mixes up what it can leave as drawn
// with more than one such list in a window. Go back to panels once it keeps its `virtual_list_nodes` sorted.
enum Piece {
    /// A kind of project, how many of it show, and whether it's the first card.
    Title(&'static str, usize, bool),
    /// A project, whether it ends its card, and whether that's the pinned ones'.
    Row(Arc<Project>, bool, bool),
}

impl Piece {
    fn key(&self) -> Cow<'_, str> {
        match self {
            Piece::Title(label, ..) => format!("group-{label}").into(),
            Piece::Row(p, _, pinned) => row_key(&p.path, *pinned),
        }
    }
}

/// How a card looks.
#[derive(Clone, Copy)]
struct Card {
    fill: Color,
    line: Color,
    radius: f32,
}

// ── Private helpers ───────────────────────
/// A project's row. A pinned one's is another than the one in its kind, so a pin closes the one and opens the other: as
/// one row it would fly across the list.
fn row_key(path: &str, pinned: bool) -> Cow<'_, str> {
    if pinned { format!("pinned-{path}").into() } else { path.into() }
}

fn group_icon(label: &str) -> &'static Icon {
    match label {
        PINNED => &icons::PIN,
        "Games" => &icons::GAMEPAD,
        "Mods" => &icons::PUZZLE,
        "Emulators" => &icons::SERVER,
        "Apps" => &icons::APP_WINDOW,
        "Tools" => &icons::WRENCH,
        "Frameworks" => &icons::LAYERS,
        "Asset packs" => &icons::IMAGES,
        "Research" => &icons::FLASK,
        "Ideas" => &icons::LIGHTBULB,
        "External" => &icons::GLOBE,
        "Archive" => &icons::ARCHIVE,
        _ => &icons::FOLDER,
    }
}

/// What couldn't be opened, then how many projects have no right `.workstation`.
fn notices(s: &App, look: &Look) -> Vec<El> {
    let list = &s.projects;
    let mut notices: Vec<El> =
        list.open_error.iter().map(|error| Notice::new(BannerTone::Danger, error).build(look)).collect();
    let missing = list.projects().iter().filter(|p| is_flagged(p)).count();
    let wrong = list.projects().iter().filter(|p| needs_attention(p)).count() - missing;
    let of = |n: usize, one: &str, more: &str| format!("{n} {}", if n == 1 { one } else { more });
    let missing = (missing > 0).then(|| of(missing, "project is", "projects are") + " missing .workstation.");
    let wrong = (wrong > 0).then(|| of(wrong, "project has", "projects have") + " an incorrect .workstation.");
    let lines: Vec<String> = missing.into_iter().chain(wrong).collect();
    if !lines.is_empty() {
        // Always a button, so the notice keeps its height when it switches.
        let show = Button::new(if list.filters.flagged { "Show all" } else { "Show them" })
            .key("show-flagged")
            .size(Size::Sm)
            .on_press(|s: &mut App| set_filters(s, |filters| filters.flagged = !filters.flagged));
        notices.push(Notice::new(BannerTone::Warning, lines.join(" ")).actions([show]).build(look));
    }
    notices
}

/// Draws what rows open over the window: a right-click menu, a form's pickers. Rows are built too late to reach the
/// layer, so the one with something open is built here as well, for that part alone.
fn open_over(rows: &Rows, pieces: &[Piece], layer: &mut Vec<El>) {
    let list = &rows.s.projects;
    let menu = list.menu.as_ref().map(|(path, _)| path.as_str());
    let open: Vec<&str> = menu.into_iter().chain(list.register.as_ref().map(|form| form.path())).collect();
    for piece in pieces {
        if let Piece::Row(p, ..) = piece
            && open.iter().any(|path| path.starts_with(&p.path))
        {
            rows.project(p, 0, layer);
        }
    }
}

impl Card {
    fn new(look: &Look) -> Card {
        let panel = Looks::of(look.root(), Node::new(&["div", "iro-panel"])).rest;
        Card {
            fill: color(&panel, "background-color"),
            line: color(&panel, "border-top-color"),
            radius: panel.length("border-top-left-radius", 0.0).unwrap_or(0.0),
        }
    }

    /// `content` on a part of the card: its top, its bottom or what's between.
    fn part(self, content: El, top: bool, bottom: bool) -> El {
        let edge = |on| if on { 1.0 } else { 0.0 };
        let round = |on| if on { self.radius } else { 0.0 };
        let part = col()
            .w_full()
            .fill(self.fill)
            .corners([round(top), round(top), round(bottom), round(bottom)])
            .border_sides([edge(top), 1.0, edge(bottom), 1.0], self.line)
            .border_layout()
            .child(content);
        // A row that lights up stays inside the round corners.
        if bottom { part.clip_rounded(self.radius) } else { part }
    }
}

/// A card's title: its kind, and how many show.
fn title(look: &Look, columns: &Columns, label: &str, count: usize) -> El {
    let title = Looks::of(look.root(), Node::new(&["div", "iro-section-title"]));
    let name = title.part(Node::new(&["h2", "iro-section-title-text"]));
    let heading = row()
        .h(px(look, "--iro-control-sm") + px(look, "--iro-space-2") * 2.0)
        .px(columns.inset)
        .gap(columns.gap)
        .items_center()
        // Over the rows' chevrons, and the name over their names.
        .child(row().w(columns.chevron).center().child(Glyph::new(group_icon(label)).size(14.0).build(&title.rest)))
        .child(row().gap(px(look, "--iro-space-2")).role("heading").child(plain(&name.rest, label)).child(words(
            look,
            count.to_string(),
            "--iro-text-sm",
            "--iro-fg-4",
        )));
    decorate(col(), &title).gap(0.0).items_stretch().w_full().child(heading)
}

fn piece(s: &App, look: &Rc<Look>, columns: Columns, card: Card, between: f32, piece: &Piece) -> El {
    match piece {
        Piece::Title(label, count, first) => {
            let part = card.part(title(look, &columns, label, *count), true, false);
            // The first card gets this room once another opens over it.
            let room = col().w_full().animated_height_auto(!first, motion::curve(look, "--iro-dur"));
            col().w_full().child(room.child(el().h(between))).child(part)
        }
        Piece::Row(p, last, _) => {
            let block = Rows { s, look, columns }.project(p, 0, &mut Vec::new());
            let line = col().w_full().border_sides([1.0, 0.0, 0.0, 0.0], card.line).border_layout();
            card.part(line.child(block), false, *last)
        }
    }
}

/// What the list is sorted by, for each project, unless that's its name.
fn amounts(s: &App) -> &HashMap<String, u64> {
    if s.projects.filters.sort == SortBy::Size { sizes::by_path(s) } else { &s.projects.edited }
}

/// What the list shows, top to bottom.
fn pieces(s: &App, groups: Vec<Group>) -> Vec<Piece> {
    let list = &s.projects;
    let filters = list.active();
    let mut pieces = Vec::new();
    for section in with_pinned(groups, &list.top, pins::of(s), list.filters.sort, amounts(s)) {
        let shown: Vec<_> =
            section.projects.into_iter().filter(|p| filters.show(p, &list.git, &list.inside)).cloned().collect();
        let count = shown.len();
        if count > 0 {
            pieces.push(Piece::Title(section.label, count, pieces.is_empty()));
            let pinned = section.label == PINNED;
            pieces.extend(shown.into_iter().enumerate().map(|(i, p)| Piece::Row(p, i + 1 == count, pinned)));
        }
    }
    pieces
}

/// The cards, one under the other. Only the rows near the window are built, however many there are.
fn cards(rows: &Rows, pieces: Rc<[Piece]>) -> El {
    let look = rows.look.clone();
    let columns = rows.columns.clone();
    let card = Card::new(&look);
    let between = px(&*look, "--iro-space-4");
    // What a row without milestones takes; the others are measured once they're near.
    let height = columns.line + px(&*look, "--iro-space-2") * 2.0 + 1.0;
    let glide = if rows.s.projects.glides { motion::spring(&look, "--iro-dur") } else { Spring::NONE };
    let (count, keys, seen) = (pieces.len(), pieces.clone(), pieces.clone());
    col()
        .w_full()
        .key("rows")
        .growth(GrowthSpec { spring: glide, ..GrowthSpec::default() })
        // Scrolled down, what's in sight stays where it is while something opens above it. At the top that shows.
        .scroll_anchor_off_top()
        .virtual_rows_key_with(
            count,
            height,
            move |_: &App, i, emit| emit(&keys[i].key()),
            move |s: &App, i| {
                let piece = piece(s, &look, columns.clone(), card, between, &pieces[i]);
                // One the filters just let in starts without a height and unfolds from there. The list's own growth
                // only eases what leaves it: a new row lands at its full height.
                let entering = s.projects.entering.contains(&*pieces[i].key());
                let motion = motion::curve(&look, "--iro-dur");
                let seen = if entering { 0.0 } else { 1.0 };
                let row = col().w_full().animated_height_auto(!entering, motion).opacity(seen).opacity_motion(motion);
                // One that leaves closes at once; without this Rune holds its place while it fades.
                row.fold_glide(motion::spring(&look, "--iro-dur")).child(piece)
            },
        )
        .on_visible_rows(move |s: &mut App, range| {
            let projects = seen[range].iter().filter_map(|piece| match piece {
                Piece::Title(..) => None,
                Piece::Row(p, ..) => Some(p.path.clone()),
            });
            reads::on_screen(s, projects.collect());
            false
        })
}

fn nothing(s: &App, look: &Look) -> El {
    let any = !s.projects.projects().is_empty();
    let title = if any { "No project matches these filters." } else { "No projects here yet." };
    let mut screen = EmptyState::new(title).icon(&icons::SEARCH);
    if any {
        let list = &s.projects;
        let all = Filters { unfinished: false, ..list.active() };
        let finished = list.top.iter().any(|p| all.show(p, &list.git, &list.inside));
        screen = screen.action(move |c| {
            let clear = Button::new("Clear filters").key("clear-all").on_press(|s: &mut App| clear_filters(s));
            // Those the search finds, or all there are, can be ones the eye hides.
            let show = Button::new("Show finished projects")
                .key("show-finished")
                .on_press(|s: &mut App| set_filters(s, |filters| filters.unfinished = false));
            vec![if finished { show } else { clear }.build(c)]
        });
    }
    row().w_full().justify_center().child(screen.build(look)).key("nothing")
}

// ── Public API ────────────────────────────
/// The key of the row of the project at `path`.
pub fn key_of(s: &App, path: &str) -> String {
    row_key(path, pins::of(s).iter().any(|pin| pin == path)).into_owned()
}

/// The key of everything the list shows, top to bottom.
pub fn keys(s: &App) -> Vec<String> {
    let list = &s.projects;
    let pieces = pieces(s, group(&list.top, list.filters.sort, amounts(s)));
    pieces.iter().map(|piece| piece.key().into_owned()).collect()
}

/// The project list of the open workstation, or why it can't be shown; a small window leaves out the remote.
pub fn view(s: &App, look: &Rc<Look>, layer: &mut Vec<El>) -> El {
    let Some(workstation) = s.workstations.current() else { return col() };
    if !workstation.available {
        let title = format!("{} wasn't found, or it has no .workstation file any more.", workstation.root.display());
        let screen = EmptyState::new(title).warning(true).text("Plug the drive back in, or remove it from the list.");
        return center(look, col().max_w(512.0).child(screen.build(&**look)));
    }
    let list = &s.projects;
    if list.scan.is_none() {
        return center(look, Spinner::new().label("Scanning").build(&**look)).key("scanning");
    }

    let columns = Columns::new(look, &s.spread);
    let pad = px(&**look, "--iro-space-4");
    let headings = columns.headings(look);
    let rows = Rows { s, look, columns };
    let groups = group(&list.top, list.filters.sort, amounts(s));
    let pieces = pieces(s, groups.clone());
    open_over(&rows, &pieces, layer);

    let headings =
        (!pieces.is_empty()).then(|| col().w_full().px(pad).pt(px(&**look, "--iro-space-2")).child(headings));
    let nothing = pieces.is_empty().then(|| nothing(s, look));
    let inside = col()
        .w_full()
        .px(pad)
        .pt(px(&**look, "--iro-space-1"))
        .pb(pad)
        .child(cards(&rows, pieces.into()))
        .children(nothing);
    col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(col().w_full().children(notices(s, look)).key("notices"))
        .child(filters::bar(s, look, &groups, layer).key("bar"))
        .child(motion::fold(look, "headings", headings))
        .child(
            col()
                .w_full()
                .grow(1.0)
                .flex_basis(0.0)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .key("project-list")
                .child(inside),
        )
}
