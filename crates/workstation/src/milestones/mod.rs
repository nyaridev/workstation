//! Milestones: a project's plans in a panel at the window's side, from the `tracks` in its `.workstation`. A project with
//! several gets a tab for each. A track shows what it is, what's being worked on with its progress, then every milestone
//! in order. Reads only.

pub mod plan;
mod steps;

// ── Imports ───────────────────────────────
use std::collections::HashSet;

use iro_ui::rune::{El, col, row, text};
use iro_ui::style::Look;
use iro_ui::{Panel, ProgressBar, ProgressTone, SectionTitle, Tab, Tabs};
use workstation_core::scan::Track;

use crate::app::App;
use crate::theme::{color, face, px, words};
use crate::{motion, panels};
use plan::{count_of, progress_of};

// ── State ─────────────────────────────────
/// The panel open on a project.
pub struct State {
    /// The project's path, so a new scan shows its newest plan.
    path: String,
    /// The track whose tab is picked; the first still in progress when it names none.
    track: Option<String>,
    /// The milestones opened or folded by hand, as their track and place: only the one being worked on starts open.
    flipped: HashSet<(String, usize)>,
    /// The tracks whose done milestones show.
    done: HashSet<String>,
}

// ── Private helpers ───────────────────────
/// Where the plan stands, as a card.
fn working_on(track: &Track, look: &Look) -> El {
    let (done, total) = count_of(&track.milestones);
    let label = |s: String| words(look, s, "--iro-text-xs", "--iro-fg-3");
    let progress = progress_of(track);
    let progress = progress.as_ref();
    let step = progress.and_then(|p| p.current.steps.iter().find(|step| !step.done));
    let name = progress.map_or("Every milestone is done", |p| p.name());
    let about = match step {
        Some(step) => step.description.as_ref(),
        None => progress.and_then(|p| p.current.description.as_ref()),
    };
    let display =
        [("font-family", "var(--iro-font-display)"), ("font-size", "var(--iro-text-base)"), ("font-weight", "500")];
    let tone = if progress.is_some() { ProgressTone::Accent } else { ProgressTone::Success };
    let bar = ProgressBar::new(Some(done as f32 / total as f32)).small(true).tone(tone);
    let bar = bar.label(format!("{} done", track.name)).build(look);
    let mut card = col()
        .w_full()
        .gap(px(look, "--iro-space-2"))
        .child(label(if progress.is_some() { "Working on" } else { "Finished" }.into()))
        .child(text(name.to_string()).font(face(look, &display)).color(color(look, "--iro-fg")).wrap());
    if let Some(about) = about {
        card = card.child(words(look, about, "--iro-text-sm", "--iro-fg-2").wrap());
    }
    if let (Some(p), Some(_)) = (progress, step) {
        card = card.child(label(format!("Part of {}", p.current.name)));
    }
    card = card.child(
        row()
            .w_full()
            .gap(px(look, "--iro-space-3"))
            .items_center()
            .child(row().grow(1.0).flex_basis(0.0).child(bar.w_full()))
            .child(label(format!("{done} of {total} done"))),
    );
    Panel::new().build(look, |_| card).w_full()
}

/// One track: what it is and where it stands, then its milestones.
fn plan_view(panel: &State, track: &Track, look: &Look) -> El {
    let list = col().w_full().child(SectionTitle::new("Milestones").build(look)).child(steps::view(panel, track, look));
    let about = words(look, &track.description, "--iro-text-sm", "--iro-fg-2").wrap();
    let top = col().w_full().gap(px(look, "--iro-space-3")).child(about).child(working_on(track, look));
    col().gap(px(look, "--iro-space-5")).child(top).child(list)
}

fn plans(panel: &State, tracks: &[Track], look: &Look, layer: &mut Vec<El>) -> El {
    let picked = tracks.iter().find(|track| Some(&track.name) == panel.track.as_ref());
    let Some(shown) = picked.or(tracks.iter().find(|track| progress_of(track).is_some())).or(tracks.first()) else {
        return col();
    };
    if tracks.len() < 2 {
        return plan_view(panel, shown, look);
    }
    let tabs = tracks.iter().map(|track| {
        let (done, total) = count_of(&track.milestones);
        Tab::new(track.name.clone(), format!("{}  {done}/{total}", track.name))
    });
    let (tabs, now) = (tabs.collect::<Vec<_>>(), shown.name.clone());
    let pick = |s: &mut App, track: &str| {
        if let Some(panel) = &mut s.milestones {
            panel.track = Some(track.to_string());
        }
    };
    let gap = px(look, "--iro-space-4");
    let page = format!("plan-{now}");
    let inside = |_: &std::rc::Rc<iro_ui::Computed>| motion::page(look, page, plan_view(panel, shown, look).pt(gap));
    Tabs::new("plans", &tabs, &now).label("Plans").on_pick(pick).panel(inside).build(look, layer)
}

// ── Public API ────────────────────────────
/// Opens a project's milestones, on a plan's tab when one is named.
pub fn open(s: &mut App, path: String, track: Option<String>) {
    s.milestones = Some(State { path, track, flipped: HashSet::new(), done: HashSet::new() });
}

/// Draws the panel while it's open.
pub fn view(s: &App, look: &Look, layer: &mut Vec<El>) {
    let Some(panel) = &s.milestones else { return };
    let Some(project) = s.projects.find(&panel.path) else { return };
    // The tabs' menus go over the panel, so they're drawn after it.
    let mut over = Vec::new();
    let inside = plans(panel, &project.tracks, look, &mut over);
    panels::build(s, look, panels::Panel::Milestones, &project.name, |_| Vec::new(), inside, layer);
    layer.extend(over);
}
