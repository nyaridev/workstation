//! Sizes: how much room each workstation and each of its projects takes, the largest first, in a panel the header opens;
//! the list sorts by it and shows it on its rows and behind them. Every file is looked at for it, so it's measured after
//! the first scan, then again only when asked or when a project comes in.

// ── Imports ───────────────────────────────
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::LazyLock;

use iro_ui::rune::{El, Tx, col, row, text};
use iro_ui::style::Look;
use iro_ui::{IconButton, IconSize, Panel, ProgressBar, Spinner, format_bytes, icons};
use workstation_core::scan::{self, Project};
use workstation_core::sizes::{self, Sizes};

use crate::app::App;
use crate::projects::filter::{Inside, nest};
use crate::theme::{color, face, px, words};
use crate::{motion, panels, when};

// ── Constants ─────────────────────────────
/// The most projects with a line of their own; the smaller ones share the last.
const LINES: usize = 100;
/// How far the largest project's bar goes, from 0 to 1, when it isn't the only one.
const LONGEST: f32 = 0.94;

// ── State ─────────────────────────────────
#[derive(Default)]
pub struct State {
    pub open: bool,
    measured: Vec<Measured>,
    /// When, in Unix seconds.
    at: i64,
    running: bool,
    /// Something changed while they were being measured, so they're measured once more.
    again: bool,
}

/// A workstation's sizes at one moment.
pub struct Measured {
    root: PathBuf,
    sizes: Sizes,
    /// Its projects, the largest first, and what's in none of them.
    projects: Vec<Room>,
    outside: u64,
}

#[derive(Debug, PartialEq)]
struct Room {
    path: String,
    name: String,
    bytes: u64,
    /// The projects inside it, which its own size counts too.
    inside: Vec<Room>,
}

impl State {
    pub fn show(&mut self, measured: Vec<Measured>) {
        (self.measured, self.at, self.running) = (measured, when::now(), false);
    }
}

impl Measured {
    pub fn new(root: PathBuf, projects: &[Project], sizes: Sizes) -> Measured {
        let (top, inside) = nest(projects);
        let projects = rooms(top.iter().map(|p| &**p), &inside, &sizes);
        let outside = sizes.total.saturating_sub(projects.iter().map(|p| p.bytes).sum());
        Measured { root, sizes, projects, outside }
    }

    /// How long the bar of something this large is, from 0 to 1, against the largest project's. By the cube root: one
    /// workstation holds projects of 100 GB and of 100 MB, and in proportion all but a few bars would have no length.
    fn length(&self, bytes: u64) -> f32 {
        let largest = self.projects.first().map_or(0, |room| room.bytes).max(1);
        let end = if self.projects.len() > 1 { LONGEST } else { 1.0 };
        ((bytes as f32 / largest as f32).cbrt() * end).min(1.0)
    }
}

// ── Private helpers ───────────────────────
fn rooms<'a>(projects: impl Iterator<Item = &'a Project>, inside: &Inside, sizes: &Sizes) -> Vec<Room> {
    let mut rooms: Vec<Room> = projects
        .map(|p| Room {
            path: p.path.clone(),
            name: p.name.clone(),
            bytes: sizes.projects.get(&p.path).copied().unwrap_or(0),
            inside: rooms(inside.get(&p.path).into_iter().flatten(), inside, sizes),
        })
        .collect();
    rooms.sort_by_key(|room| std::cmp::Reverse(room.bytes));
    rooms
}

/// The open workstation's sizes, once they're measured.
fn current(s: &App) -> Option<&Measured> {
    let open = s.workstations.current()?;
    s.sizes.measured.iter().find(|measured| measured.root == open.root)
}

fn unknown(s: &App) -> bool {
    let known = by_path(s);
    s.projects.projects().iter().any(|p| !known.contains_key(&p.path))
}

/// Measures every workstation that's there; the last sizes stay on screen meanwhile.
fn measure(s: &mut App) {
    if s.sizes.running {
        s.sizes.again = true;
        return;
    }
    let listed = s.workstations.listing.iter().flat_map(|listing| &listing.workstations);
    let roots: Vec<PathBuf> = listed.filter(|w| w.available).map(|w| w.root.clone()).collect();
    s.sizes.running = true;
    let work = move |_| {
        let measured = roots.into_iter().map(|root| {
            let projects = scan::scan(&root).projects;
            let paths: Vec<String> = projects.iter().map(|p| p.path.clone()).collect();
            let sizes = sizes::measure(&root, &paths);
            Measured::new(root, &projects, sizes)
        });
        Ok(measured.collect())
    };
    s.jobs.run("sizes", work, |s, measured, tx| {
        done(s, measured, tx);
        // Rune shows at once what no click asked for, unless told to move.
        tx.animated();
    });
}

/// Shows what was measured, then measures once more if something changed meanwhile.
fn done(s: &mut App, measured: Result<Vec<Measured>, String>, tx: &mut Tx) {
    s.sizes.running = false;
    match measured {
        Ok(measured) => s.sizes.show(measured),
        Err(error) => s.fail("Couldn't measure the disk space", error, tx),
    }
    if std::mem::take(&mut s.sizes.again) {
        measure(s);
    }
}

/// A name and its size over its bar.
fn line(look: &Look, name: &str, bytes: u64, of: &Measured, deep: usize) -> El {
    let tone = if deep == 0 { "--iro-fg" } else { "--iro-fg-2" };
    let gap = px(look, "--iro-space-3");
    let name_el = words(look, name, "--iro-text-sm", tone).truncate();
    let head = row()
        .w_full()
        .gap(gap)
        .items_center()
        .child(row().grow(1.0).flex_basis(0.0).min_w(0.0).child(name_el))
        .child(words(look, format_bytes(bytes), "--iro-text-sm", "--iro-fg-2"));
    let bar = ProgressBar::new(Some(of.length(bytes))).small(true).label(format!("{name}'s size")).build(look);
    col()
        .w_full()
        .pl(px(look, "--iro-space-4") * deep as f32)
        .py(px(look, "--iro-space-2"))
        .gap(px(look, "--iro-space-1"))
        .child(head)
        .child(bar.w_full())
}

fn lines(look: &Look, rooms: &[Room], of: &Measured, deep: usize, out: &mut Vec<El>) {
    for room in rooms {
        out.push(line(look, &room.name, room.bytes, of, deep).key(format!("size-{}", room.path)));
        lines(look, &room.inside, of, deep + 1, out);
    }
}

fn workstation(look: &Look, name: &str, measured: &Measured, at: i64) -> El {
    let small = |s: String| words(look, s, "--iro-text-xs", "--iro-fg-3");
    let big =
        [("font-family", "var(--iro-font-display)"), ("font-size", "var(--iro-text-2xl)"), ("font-weight", "600")];
    let count = measured.projects.len();
    let ago = when::ago(at, when::now()).unwrap_or_else(|| "over a month ago".into());
    let card = col()
        .w_full()
        .gap(px(look, "--iro-space-1"))
        .child(small(name.to_string()))
        .child(text(format_bytes(measured.sizes.total)).font(face(look, &big)).color(color(look, "--iro-fg")))
        .child(small(format!("{count} project{}, measured {ago}", if count == 1 { "" } else { "s" })));

    let (own, rest) = measured.projects.split_at(count.min(LINES));
    let mut list = Vec::new();
    lines(look, own, measured, 0, &mut list);
    if !rest.is_empty() {
        let bytes = rest.iter().map(|room| room.bytes).sum();
        list.push(line(look, &format!("{} smaller projects", rest.len()), bytes, measured, 0).key("size-smaller"));
    }
    list.push(line(look, "Outside any project", measured.outside, measured, 0).key("size-outside"));
    col()
        .w_full()
        .gap(px(look, "--iro-space-3"))
        .child(Panel::new().build(look, |_| card).w_full())
        .child(col().w_full().role("list").label(format!("Sizes in {name}")).children(list))
        .key(format!("sizes-{}", measured.root.display()))
}

// ── Public API ────────────────────────────
/// How many bytes each project of the open workstation takes, by its path; empty until they're measured.
pub fn by_path(s: &App) -> &HashMap<String, u64> {
    static NONE: LazyLock<HashMap<String, u64>> = LazyLock::new(HashMap::new);
    current(s).map_or(&NONE, |measured| &measured.sizes.projects)
}

/// How long the bar behind the project at `path` is, from 0 to 1; 0 while the bars are off.
pub fn bar(s: &App, path: &str) -> f32 {
    let measured = current(s).filter(|_| s.settings.look.size_bars);
    let bytes = |measured: &Measured| measured.sizes.projects.get(path).copied();
    measured.and_then(|m| Some(m.length(bytes(m)?))).unwrap_or(0.0)
}

/// Whether nothing has been measured yet, and it's being done.
pub fn first_time(s: &App) -> bool {
    s.sizes.running && s.sizes.measured.is_empty()
}

/// Measures when the list shows a project whose size isn't known.
pub fn read(s: &mut App) {
    if unknown(s) {
        measure(s);
    }
}

/// Measures again what has been: files are gone.
pub fn again(s: &mut App) {
    if !s.sizes.measured.is_empty() {
        measure(s);
    }
}

/// Opens the panel, and measures unless every workstation there has been.
pub fn open(s: &mut App) {
    s.sizes.open = true;
    let known = |root: &PathBuf| s.sizes.measured.iter().any(|m| m.root == *root);
    let listed = s.workstations.listing.iter().flat_map(|listing| &listing.workstations);
    if !s.sizes.running && !listed.filter(|w| w.available).all(|w| known(&w.root)) {
        measure(s);
    }
}

/// Draws the panel while it's open.
pub fn view(s: &App, look: &Look, layer: &mut Vec<El>) {
    let state = &s.sizes;
    if !state.open {
        return;
    }
    let listed = s.workstations.listing.iter().flat_map(|listing| &listing.workstations);
    let shown = listed.filter_map(|w| Some((w, state.measured.iter().find(|m| m.root == w.root)?)));
    let shown: Vec<El> = shown.map(|(w, measured)| workstation(look, &w.name, measured, state.at)).collect();
    let waiting = state.running && shown.is_empty();
    let body = if waiting {
        let gap = px(look, "--iro-space-3");
        let wait = "Measuring every file. This can take a minute.";
        let wait = row()
            .w_full()
            .gap(gap)
            .items_center()
            .child(Spinner::new().build(look))
            .child(words(look, wait, "--iro-text-sm", "--iro-fg-2").wrap());
        motion::page(look, "sizes-wait", wait)
    } else if shown.is_empty() {
        motion::page(look, "sizes-none", words(look, "Nothing is measured yet.", "--iro-text-sm", "--iro-fg-2"))
    } else {
        motion::page(look, "sizes", col().w_full().gap(px(look, "--iro-space-6")).children(shown))
    };
    let again = |c: &std::rc::Rc<iro_ui::Computed>| {
        if waiting {
            return Vec::new();
        }
        let again = IconButton::new(&icons::REFRESH, "Measure again").key("sizes-again").size(IconSize::Sm);
        vec![again.loading(state.running).on_press(measure).build(c)]
    };
    panels::build(s, look, panels::Panel::Sizes, "Disk space", again, body, layer);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake;

    #[test]
    fn the_largest_come_first_and_what_is_inside_goes_under_its_project() {
        let projects = fake::projects();
        let of = [("frameworks/kit/", 50), ("frameworks/kit/kit-ui/", 30), ("tools/rename/", 70)];
        let sizes = Sizes { total: 200, projects: of.map(|(path, bytes)| (path.to_string(), bytes)).into() };
        let measured = Measured::new("work".into(), &projects, sizes);
        let first: Vec<_> = measured.projects.iter().take(2).map(|room| (room.path.as_str(), room.bytes)).collect();
        assert_eq!(first, [("tools/rename/", 70), ("frameworks/kit/", 50)]);
        assert!(measured.projects[1].inside.iter().any(|room| room.bytes == 30));
        assert_eq!(measured.outside, 80, "what's inside a project isn't taken off twice");
    }

    #[test]
    fn a_project_that_comes_in_has_them_measured_again() {
        let mut s = fake::sized();
        assert!(!unknown(&s));
        let scan = s.projects.scan.as_mut().unwrap();
        scan.projects.push(Project { path: "tools/new/".into(), ..scan.projects[0].clone() });
        assert!(unknown(&s));
    }

    #[test]
    fn a_change_while_they_are_measured_has_them_measured_once_more() {
        let (mut s, mut tx) = (fake::sized(), Tx::default());
        again(&mut s);
        again(&mut s);
        done(&mut s, Ok(Vec::new()), &mut tx);
        assert!(s.sizes.running, "what went meanwhile still counts in the first ones");
        done(&mut s, Ok(Vec::new()), &mut tx);
        assert!(!s.sizes.running);
    }

    #[test]
    fn the_largest_bar_ends_near_the_edge_and_small_ones_still_show() {
        let projects = fake::projects();
        let of = [("tools/rename/", 160_000_000_000), ("games/godot/swamp/", 160_000_000)];
        let sizes = Sizes { total: 200_000_000_000, projects: of.map(|(path, n)| (path.to_string(), n)).into() };
        let many = Measured::new("work".into(), &projects, sizes.clone());
        assert_eq!(many.length(160_000_000_000), LONGEST);
        assert!((many.length(160_000_000) - LONGEST / 10.0).abs() < 0.001, "a thousandth is a tenth as long");
        assert_eq!((many.length(0), many.length(u64::MAX)), (0.0, 1.0));
        let tool: Vec<_> = projects.into_iter().filter(|p| p.path == "tools/rename/").collect();
        assert_eq!(Measured::new("work".into(), &tool, sizes).length(160_000_000_000), 1.0, "the only one fills it");
    }
}
