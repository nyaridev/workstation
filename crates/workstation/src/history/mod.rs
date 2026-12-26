//! History: a repo's git overview in a panel at the window's side.

use crate::app::App;

/// The panel open on a repo.
pub struct State {
    pub path: String,
    pub name: String,
}

/// Opens the git overview of the repo at `path`, named `name`.
pub fn open(s: &mut App, path: String, name: String) {
    s.history = Some(State { path, name });
}
