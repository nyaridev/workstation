//! Milestones: a project's whole plan in a panel at the window's side.

pub mod plan;

use crate::app::App;

/// The panel open on a project.
pub struct State {
    /// The project's path, so a new scan shows its newest plan.
    pub path: String,
    /// The plan whose tab is picked, when it has several.
    pub track: Option<String>,
}

/// Opens a project's milestones, on a plan's tab when one is named.
pub fn open(s: &mut App, path: String, track: Option<String>) {
    s.milestones = Some(State { path, track });
}
