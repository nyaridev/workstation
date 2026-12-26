//! Filters: the bar above the list. One line holds the search and a square Filters button whose menu has the order (name
//! or last edited), tags, status, owner, stack and three switches; the kind chips go under it, then the filters in use as
//! removable chips, only when there are any.

// ── Imports ───────────────────────────────
use iro_ui::paint::{Looks, decorate};
use iro_ui::rune::{El, Shadow, TextEdit, col, row};
use iro_ui::style::Look;
use iro_ui::{
    Button, Checkbox, Chip, ChipSize, Field, Glyph, MultiSelect, Node, Popover, Segmented, SegmentedOption,
    SegmentedSize, Select, SelectOption, Size, TextField, Variant, headless, icons, tooltip,
};
use workstation_core::scan::STATUSES;

use super::filter::{ANY, Filters, Group, SortBy, values_in_use};
use super::{clear_filters, set_filters};
use crate::app::App;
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

/// The square Filters button: the search field's outline, lit like a dropdown while its menu is open.
fn filters_button(s: &App, look: &Look, set: usize) -> El {
    let open = s.projects.filters_open;
    let edge = if open { "var(--iro-focus)" } else { "var(--iro-edge)" };
    let node = Node::new(&["button", "iro-icon-button"])
        .attr("data-variant", Some("ghost"))
        .attr("data-size", Some("sm"))
        .attr("aria-pressed", Some((set > 0).to_string()));
    let field = [
        ("background-color", "var(--iro-field)"),
        ("border-top-color", edge),
        ("border-right-color", edge),
        ("border-bottom-color", edge),
        ("border-left-color", edge),
    ];
    let mut l = Looks::of(look.root(), styled(node.clone(), &field));
    let hover = styled(
        node.state(iro_ui::Ps::Hover, true),
        &[("background-color", "var(--iro-field-hover)"), ("border-top-color", "var(--iro-fg-4)")],
    );
    l.hover = look.root().child(hover);
    let label = if set > 0 { format!("Filters ({set} set)") } else { "Filters".into() };
    let mut button = decorate(row(), &l).center().child(Glyph::new(&icons::SLIDERS).build(&l.rest)).key("filters");
    if open {
        let color = color(look, "--iro-focus");
        button = button.box_shadow(Shadow { x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color, inset: false });
    }
    tooltip(headless::Button::new(button).label(label.clone()).expanded(open).build(), label)
}

/// The Filters menu: each filter on its own line, full width.
fn menu(s: &App, look: &Look, layer: &mut Vec<El>) -> El {
    let list = &s.projects;
    let filters = &list.filters;
    // The popover's padding and edge, on both sides.
    let width = px(look, "--iro-space-6") * MENU - px(look, "--iro-space-4") * 2.0 - 2.0;
    let select = ["div", "iro-select"];

    let order = [SegmentedOption::new("name", "Name"), SegmentedOption::new("edited", "Last edited")];
    let now = if filters.sort == SortBy::Name { "name" } else { "edited" };
    let sort = Field::new("Sort by").build(look, &["div", "iro-segmented"], |body, name| {
        Segmented::new("sort", &order, now)
            .size(SegmentedSize::Sm)
            .full(true)
            .label(name)
            .on_pick(|s: &mut App, picked| {
                let sort = if picked == "edited" { SortBy::Edited } else { SortBy::Name };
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

    let search = TextField::new("search", &list.search)
        .size(Size::Sm)
        .label("Search projects")
        .placeholder("Search name, description, path, stack, notes…")
        .start(&icons::SEARCH)
        .on_edit(|s: &mut App| &mut s.projects.search)
        .search(|s: &mut App| s.projects.search = TextEdit::new(""))
        .build(look);
    // The menu's lists open over it, so it's drawn into the layer before they are.
    let mut lists = Vec::new();
    let content = if list.filters_open { menu(s, look, &mut lists) } else { col() };
    let button = Popover::new("filters-menu", list.filters_open, filters_button(s, look, set.len()))
        .title("Filters")
        .placement(headless::Placement::BottomEnd)
        .content(|_| content)
        .on_toggle(|s: &mut App, open| s.projects.filters_open = open)
        .build(look, layer);
    layer.extend(lists);
    let line = row()
        .w_full()
        .gap(px(look, "--iro-space-2"))
        .items_center()
        .child(row().grow(1.0).flex_basis(0.0).min_w(0.0).child(search.w_full()))
        .child(button);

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
            // shortcut: clean's picked chip is a faint gray without an edge, which stands out less on the liquid
            // backdrop than the outlined ones beside it; an iro-ui chip made for a backdrop would replace this.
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

    let mut bar = col()
        .w_full()
        .px(px(look, "--iro-space-4"))
        .py(px(look, "--iro-space-3"))
        .border_sides([0.0, 0.0, 1.0, 0.0], color(look, "--iro-line"))
        .child(line)
        .child(kinds);
    if !set.is_empty() {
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
        bar = bar.child(chips.child(clear).mt(px(look, "--iro-space-3")).key("filters-in-use"));
    }
    bar
}
