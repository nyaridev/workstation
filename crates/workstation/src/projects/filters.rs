//! Filters: the bar above the list. One rounded bar holds the search and the Filters button, whose menu has the order (name
//! or last edited), tags, status, owner, stack and three switches. An eye beside it shows or hides finished projects. The
//! kind chips go under it, then the filters in use as removable chips, only when there are any.

// ── Imports ───────────────────────────────
use iro_ui::paint::{Looks, anim, decorate, transition};
use iro_ui::rune::{El, Live, TextEdit, Tx, col, el, row};
use iro_ui::style::Look;
use iro_ui::{
    Button, Checkbox, Chip, ChipSize, Computed, Field, IconButton, IconSize, IconVariant, MultiSelect, Node, Popover,
    Segmented, SegmentedOption, SegmentedSize, Select, SelectOption, Size, TextField, Variant, Within, headless, icons,
};
use workstation_core::scan::STATUSES;

use super::filter::{ANY, Filters, Group, SortBy, values_in_use};
use super::{clear_filters, set_filters};
use crate::app::App;
use crate::motion;
use crate::theme::{color, px, styled};

// ── Constants ─────────────────────────────
/// The Filters menu's width, as its popover draws it, and what its padding and edge take of it.
const MENU: f32 = 11.0;
const NAMES: [(&str, &str); 3] = [("Status", "Any status"), ("Owner", "Any owner"), ("Stack", "Any stack")];

// ── Types ─────────────────────────────────
/// A filter that's set: its chip's words, how a screen reader names its ×, and what takes it off.
type Set = (String, String, Box<dyn Fn(&mut Filters)>);

/// A switch of the menu: whether it's on, its words, and what a click does.
type Flag = (bool, &'static str, fn(&mut Filters));

// ── Private helpers ───────────────────────
fn picker(filters: &mut Filters, i: usize) -> &mut String {
    match i {
        0 => &mut filters.status,
        1 => &mut filters.owner,
        _ => &mut filters.stack,
    }
}

/// The filters set in the menu.
fn in_use(filters: &Filters) -> Vec<Set> {
    let mut chips: Vec<Set> = Vec::new();
    let mut now = filters.clone();
    for (i, (name, _)) in NAMES.iter().enumerate() {
        let value = picker(&mut now, i).clone();
        if value != ANY {
            let label = format!("{name}: {value}");
            chips.push((label.clone(), format!("Remove {label}"), Box::new(move |f| *picker(f, i) = ANY.into())));
        }
    }
    let flags: [Flag; 3] = [
        (filters.changed, "Has changes", |f| f.changed = false),
        (filters.flagged, "Needs attention", |f| f.flagged = false),
        (filters.planned, "Milestones in progress", |f| f.planned = false),
    ];
    for (on, name, off) in flags {
        if on {
            chips.push((name.into(), format!("Remove {name}"), Box::new(off)));
        }
    }
    for tag in &filters.tags {
        let gone = tag.clone();
        let off = move |f: &mut Filters| f.tags.retain(|t| *t != gone);
        chips.push((format!("#{tag}"), format!("Stop filtering by {tag}"), Box::new(off)));
    }
    chips
}

/// The Filters button at the search's end, with how many are set.
fn filters_button(s: &App, within: &impl Within, set: usize) -> El {
    let label = if set > 0 { format!("Filters · {set}") } else { "Filters".into() };
    let on = set > 0 || s.projects.filters_open;
    let button = Button::new(label).key("filters").size(Size::Sm).variant(Variant::Ghost).icon(&icons::SLIDERS);
    button.pressed(on).build(within)
}

/// The eye beside the search: open while finished projects show.
fn eye(filters: &Filters, look: &Look) -> El {
    let (icon, label) = if filters.unfinished {
        (&icons::EYE_OFF, "Show finished projects")
    } else {
        (&icons::EYE, "Hide finished projects")
    };
    IconButton::new(icon, label)
        .key("finished")
        .variant(IconVariant::Secondary)
        .size(IconSize::Lg)
        .on_press(|s: &mut App| set_filters(s, |filters| filters.unfinished = !filters.unfinished))
        .build(look)
        .radius(999.0)
}

/// How far the search bar's edge is lit, from 0 to 1.
pub struct SearchEdge(Live<f32>);

impl Default for SearchEdge {
    fn default() -> SearchEdge {
        SearchEdge(Live::new(0.0))
    }
}

/// `field`, lighting `edge` while it has focus. The Filters button in the same bar doesn't: its menu takes the focus at
/// once, so the edge would only flash.
fn lighting(edge: &SearchEdge, field: El) -> El {
    let edge = edge.0.clone();
    field.on_focus_within_change_any(move |on, tx: &mut Tx| {
        tx.live_only();
        // A click on a field lands everything that moves in its frame, so the fade starts in the next one: what a read
        // asks for waits until then.
        let edge = edge.clone();
        tx.read_presented_erased("", move |_, _, tx| {
            tx.live_only();
            tx.read_presented_erased("", move |_, _, tx| {
                tx.live_only();
                edge.set(if on { 1.0 } else { 0.0 });
            });
        });
    })
}

/// The search and the Filters button in one rounded bar.
// shortcut: iro-ui's TextField takes no button of the app's own inside it, so its box is drawn here around a field
// without one; a slot for that in TextField would replace this.
fn search_bar(s: &App, look: &Look, set: usize, menu: El, layer: &mut Vec<El>) -> El {
    let round = [("--iro-radius-md", "999px")];
    let node = styled(Node::new(&["span", "iro-text-field"]).attr("data-size", Some("lg")), &round);
    let l = Looks::of(look.root(), node.clone());
    let focused = look.root().child(node.state(iro_ui::Ps::FocusWithin, true));
    let bare = [
        ("--iro-input", "transparent"),
        ("--iro-input-hover", "transparent"),
        ("--iro-edge", "transparent"),
        ("--iro-edge-hover", "transparent"),
        ("--iro-shadow-well", "none"),
        ("--iro-field-focus-edge", "transparent"),
        ("--iro-field-focus-ring", "none"),
    ];
    let inside = look.root().child(styled(Node::new(&["div"]), &bare));

    let field = TextField::new("search", &s.projects.search)
        .label("Search projects")
        .placeholder("Search projects")
        .start(&icons::SEARCH)
        .on_edit(|s: &mut App| &mut s.projects.search)
        .search(|s: &mut App| s.projects.search = TextEdit::new(""))
        .build(&inside);
    let line = el().w(1.0).h(px(look, "--iro-space-4")).fill(color(look, "--iro-line-strong")).key("line");
    let filters = Popover::new("filters-menu", s.projects.filters_open, filters_button(s, look, set))
        .title("Filters")
        .placement(headless::Placement::BottomEnd)
        .content(|_| menu)
        .on_toggle(|s: &mut App, open| s.projects.filters_open = open)
        .build(look, layer);
    // The button sits as far from the bar's end as from its top.
    let end = (l.rest.length("height", 0.0).unwrap_or(0.0) - px(look, "--iro-control-sm")) / 2.0;
    let gap = px(look, "--iro-space-2");
    let fade = |c: &Computed| anim(transition(c, "border-color"));
    let edge = el()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radius(999.0)
        .border(1.0, color(&focused, "border-top-color"))
        .inert()
        .a11y_hidden()
        .live_opacity(s.projects.search_edge.0.smooth_with(fade(&focused)).rest_with(fade(&l.rest)));
    let bar = decorate(row(), &l)
        .w_full()
        .gap(gap)
        .pl(px(look, "--iro-space-1"))
        .pr(end)
        .child(lighting(
            &s.projects.search_edge,
            row().grow(1.0).flex_basis(0.0).min_w(0.0).child(field.w_full()).key("field"),
        ))
        .child(line)
        .child(filters);
    // Beside the bar, not in it: there it would be drawn inside the bar's own edge.
    col().w_full().child(bar).child(edge)
}

/// The Filters menu: each filter on its own line, full width.
fn menu(s: &App, look: &Look, layer: &mut Vec<El>) -> El {
    let list = &s.projects;
    let filters = &list.filters;
    // The popover's padding and edge, on both sides.
    let width = px(look, "--iro-space-6") * MENU - px(look, "--iro-space-4") * 2.0 - 2.0;
    let select = ["div", "iro-select"];

    let order = [
        SegmentedOption::new("name", "Name"),
        SegmentedOption::new("edited", "Last edited"),
        SegmentedOption::new("size", "Size"),
    ];
    let sort = Field::new("Sort by").build(look, &["div", "iro-segmented"], |body, name| {
        Segmented::new("sort", &order, filters.sort.name())
            .size(SegmentedSize::Sm)
            .full(true)
            .label(name)
            .on_pick(|s: &mut App, picked| {
                let sort = SortBy::named(picked);
                set_filters(s, |filters| filters.sort = sort);
            })
            .build(body)
    });
    let tags: Vec<_> = list.tags.iter().map(|(tag, n)| SelectOption::new(tag, tag).hint(n.to_string())).collect();
    let tags = Field::new("Tags").build(look, &select, |body, name| {
        MultiSelect::new("filter-tags", &tags, &filters.tags, &list.pickers[0])
            .size(Size::Sm)
            .width(width)
            .placeholder("Any tag")
            .empty_text("No tag matches.")
            .label(name)
            .on_change(
                |s: &mut App| &mut s.projects.pickers[0],
                |s: &mut App, picked, _| set_filters(s, |filters| filters.tags = picked),
            )
            .build(body, layer)
    });

    let projects = list.projects();
    let mut statuses = values_in_use(projects.iter().map(|p| &p.status));
    // From first idea to done, as they're listed; unknown ones go last.
    statuses.sort_by_key(|status| STATUSES.iter().position(|s| s == status).unwrap_or(STATUSES.len()));
    let values = [
        statuses,
        values_in_use(projects.iter().flat_map(|p| &p.owner)),
        values_in_use(projects.iter().flat_map(|p| &p.stack)),
    ];
    let mut now = filters.clone();
    let mut pickers = Vec::new();
    for (i, ((name, any), values)) in NAMES.into_iter().zip(values).enumerate() {
        let options: Vec<_> = std::iter::once(SelectOption::new(ANY, any))
            .chain(values.iter().map(|value| SelectOption::new(value, value)))
            .collect();
        let value = picker(&mut now, i).clone();
        let field = Field::new(name).build(look, &select, |body, name| {
            Select::new(format!("filter-{i}"), &options, &list.pickers[i + 1])
                .value(Some(&value))
                .size(Size::Sm)
                .width(width)
                .label(name)
                .on_choose(
                    move |s: &mut App| &mut s.projects.pickers[i + 1],
                    move |s: &mut App, picked, _| set_filters(s, |filters| *picker(filters, i) = picked.into()),
                )
                .build(body, layer)
        });
        pickers.push(field);
    }

    let checks: [Flag; 3] = [
        (filters.changed, "Has changes", |f| f.changed = !f.changed),
        (filters.flagged, "Needs attention", |f| f.flagged = !f.flagged),
        (filters.planned, "Milestones in progress", |f| f.planned = !f.planned),
    ];
    let checks = checks.map(|(on, label, flip)| {
        Checkbox::new(on).key(label).label(label).on_toggle(move |s: &mut App| set_filters(s, flip)).build(look)
    });
    let gap = px(look, "--iro-space-2");
    col()
        .w(width)
        .gap(px(look, "--iro-space-3"))
        .child(sort)
        .child(tags)
        .children(pickers)
        .child(col().gap(gap).items_start().mt(px(look, "--iro-space-1")).children(checks))
}

// ── Public API ────────────────────────────
/// The bar; `groups` are every kind there is, whatever the filters.
pub fn bar(s: &App, look: &Look, groups: &[Group], layer: &mut Vec<El>) -> El {
    let list = &s.projects;
    let filters = &list.filters;
    let gap = px(look, "--iro-space-1");
    let set = in_use(filters);

    // The menu's lists open over it, so it's drawn into the layer before they are.
    let mut lists = Vec::new();
    let content = if list.filters_open { menu(s, look, &mut lists) } else { col() };
    let search = search_bar(s, look, set.len(), content, layer);
    let line = row()
        .w_full()
        .gap(px(look, "--iro-space-2"))
        .items_center()
        .child(row().grow(1.0).flex_basis(0.0).min_w(0.0).child(search))
        .child(eye(filters, look));
    layer.extend(lists);

    // The kinds count what the other filters let through, so each says what clicking it shows. One they leave nothing of
    // goes away, unless it's the one picked.
    let others = Filters { group: ANY.into(), ..list.active() };
    let count = |g: &Group| g.projects.iter().filter(|p| others.show(p, &list.git, &list.inside)).count();
    let counts: Vec<(&str, usize)> = groups.iter().map(|g| (g.label, count(g))).collect();
    let all = (ANY, counts.iter().map(|(_, n)| n).sum());
    let kinds =
        std::iter::once(all).chain(counts).filter(|(label, n)| *n > 0 || *label == ANY || *label == filters.group);
    let kinds = kinds.map(|(label, n)| {
        let picked = filters.group == label;
        let words = if label == ANY { "All" } else { label };
        let kind = label.to_string();
        let mut chip = Chip::new(words)
            .key(format!("kind-{words}"))
            .count(n)
            .selected(picked)
            .on_press(move |s: &mut App| set_filters(s, |filters| filters.group = kind.clone()))
            .build(look);
        if picked {
            // shortcut: clean's picked chip is a faint gray without an edge, which stands out less than the outlined ones
            // beside it; an iro-ui chip that stands out more would replace this.
            let fill = styled(
                Node::new(&["span"]),
                &[("background-color", "color-mix(in oklab, var(--iro-fg) 12%, var(--iro-bg))")],
            );
            let fill = color(&look.root().child(fill), "background-color");
            chip = chip.fill(fill).hover_fill(fill).border(1.0, color(look, "--iro-line-strong"));
        }
        chip.key(format!("kind-chip-{words}"))
    });
    let kinds = row().w_full().flex_wrap().gap(gap).mt(px(look, "--iro-space-3")).label("Kind").children(kinds);

    let bar = col()
        .w_full()
        .px(px(look, "--iro-space-4"))
        .py(px(look, "--iro-space-3"))
        .border_sides([0.0, 0.0, 1.0, 0.0], color(look, "--iro-line"))
        .child(line)
        .child(kinds);
    let chips = (!set.is_empty()).then(|| {
        let chips = set.into_iter().map(|(label, remove, off)| {
            Chip::new(label.clone())
                .key(format!("set-{label}"))
                .size(ChipSize::Sm)
                .selected(true)
                .on_remove(remove, move |s: &mut App| set_filters(s, &off))
                .build(look)
                .key(format!("set-chip-{label}"))
        });
        let clear = Button::new("Clear filters").key("clear-filters").size(Size::Sm).variant(Variant::Ghost);
        let clear = clear.on_press(|s: &mut App| clear_filters(s)).build(look);
        let chips = row().w_full().flex_wrap().gap(gap).items_center().label("Filters in use").children(chips);
        chips.child(clear).pt(px(look, "--iro-space-3"))
    });
    bar.child(motion::fold(look, "filters-in-use", chips))
}
