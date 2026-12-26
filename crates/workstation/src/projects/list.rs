//! List: the projects of the open workstation: the notices, the filters bar, then a card per kind with a row for each
//! project the filters let through.

// ── Imports ───────────────────────────────
use std::rc::Rc;

use iro_ui::paint::{Looks, decorate};
use iro_ui::rune::{Cx, El, Icon, ScrollSpec, col, row};
use iro_ui::style::Look;
use iro_ui::{BannerTone, Button, EmptyState, Glyph, Node, Panel, Size, Spinner, icons};

use super::filter::{Group, group, is_flagged};
use super::line::Columns;
use super::row::Rows;
use super::{clear_filters, filters, set_filters};
use crate::app::App;
use crate::shell::{Notice, center};
use crate::theme::{color, plain, px, words};

// ── Private helpers ───────────────────────
fn group_icon(label: &str) -> &'static Icon {
    match label {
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

/// What couldn't be read or opened, then how many projects miss their `.workstation`.
fn notices(s: &App, look: &Look) -> Vec<El> {
    let list = &s.projects;
    let errors = list.scan.iter().flat_map(|scan| &scan.errors).chain(&list.open_error);
    let mut notices: Vec<El> = errors.map(|error| Notice::new(BannerTone::Danger, error).build(look)).collect();
    let flagged = list.projects().iter().filter(|p| is_flagged(p)).count();
    if flagged > 0 {
        let what = if flagged == 1 { "project is" } else { "projects are" };
        // Always a button, so the notice keeps its height when it switches.
        let show = Button::new(if list.filters.flagged { "Show all" } else { "Show them" })
            .key("show-flagged")
            .size(Size::Sm)
            .on_press(|s: &mut App| set_filters(s, |filters| filters.flagged = !filters.flagged));
        let line = format!("{flagged} {what} missing .workstation.");
        notices.push(Notice::new(BannerTone::Warning, line).actions([show]).build(look));
    }
    notices
}

/// One kind of project as a card: its title with how many show, then a row for each.
fn card(rows: &Rows, group: &Group, layer: &mut Vec<El>) -> El {
    let look = &**rows.look;
    let columns = rows.columns;
    let title = Looks::of(look.root(), Node::new(&["div", "iro-section-title"]));
    let name = title.part(Node::new(&["h2", "iro-section-title-text"]));
    let heading = row()
        .h(px(look, "--iro-control-sm") + px(look, "--iro-space-2") * 2.0)
        .px(columns.inset)
        .gap(columns.gap)
        .items_center()
        // Over the rows' chevrons, and the name over their names.
        .child(
            row().w(columns.chevron).center().child(Glyph::new(group_icon(group.label)).size(14.0).build(&title.rest)),
        )
        .child(
            row().gap(px(look, "--iro-space-2")).role("heading").child(plain(&name.rest, group.label)).child(words(
                look,
                group.projects.len().to_string(),
                "--iro-text-sm",
                "--iro-fg-4",
            )),
        );
    let line = color(look, "--iro-line");
    let lines = group.projects.iter().map(|p| {
        let block = rows.project(p, 0, layer);
        col().w_full().border_sides([1.0, 0.0, 0.0, 0.0], line).border_layout().child(block).key(p.path.clone())
    });
    let lines: Vec<El> = lines.collect();
    let panel = Looks::of(look.root(), Node::new(&["div", "iro-panel"])).rest;
    let radius = panel.length("border-top-left-radius", 0.0).unwrap_or(0.0);
    let inside = decorate(col(), &title).gap(0.0).items_stretch().w_full().clip_rounded(radius - 1.0);
    let card = Panel::new().padded(false).build(look, |_| inside.child(heading).children(lines));
    card.w_full().key(format!("group-{}", group.label))
}

fn nothing(s: &App, look: &Look) -> El {
    let any = !s.projects.projects().is_empty();
    let title = if any { "No project matches these filters." } else { "No projects here yet." };
    let mut screen = EmptyState::new(title).icon(&icons::SEARCH);
    if any {
        screen = screen.action(|c| {
            vec![Button::new("Clear filters").key("clear-all").on_press(|s: &mut App| clear_filters(s)).build(c)]
        });
    }
    row().w_full().justify_center().child(screen.build(look)).key("nothing")
}

// ── Public API ────────────────────────────
/// The project list of the open workstation, or why it can't be shown.
pub fn view(s: &App, cx: &Cx<App>, look: &Rc<Look>, layer: &mut Vec<El>) -> El {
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

    let (width, _) = cx.window_size();
    let columns = Columns::new(look, width);
    let pad = px(&**look, "--iro-space-4");
    let rows = Rows { s, cx, look, columns, width: width - pad * 2.0 - 2.0 };
    let groups = group(&list.top, list.filters.sort, &list.edited);
    let filters = list.active();
    let shown = groups.iter().map(|group| Group {
        label: group.label,
        projects: group.projects.iter().copied().filter(|p| filters.show(p, &list.git, &list.inside)).collect(),
    });
    let cards: Vec<El> =
        shown.filter(|group| !group.projects.is_empty()).map(|group| card(&rows, &group, layer)).collect();

    let mut inside = col().w_full().px(pad).pt(pad).pb(pad).gap(pad);
    inside = if cards.is_empty() { inside.child(nothing(s, look)) } else { inside.children(cards) };
    col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(col().w_full().children(notices(s, look)).key("notices"))
        .child(filters::bar(s, look, &groups, layer).key("bar"))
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
