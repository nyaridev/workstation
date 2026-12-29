//! Taskbar: what a right click on Workstation's taskbar button offers on Windows: the pinned projects, Settings and Quit.
//! Windows draws the menu itself, and starts the app again with an argument for what's picked; that start hands it to the
//! running copy.

// ── Imports ───────────────────────────────
use iro_ui::rune::{JumpItem, JumpList, set_jump_list};

use crate::config::INSTALLED;

// ── Constants ─────────────────────────────
/// What every argument here starts with, so nothing else takes it for its own.
const PICK: &str = "--pick=";
const SETTINGS: &str = "settings";
const QUIT: &str = "quit";
const PROJECT: &str = "project:";

// ── Types ─────────────────────────────────
/// What was picked.
#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    /// A project, by its path in the workstation.
    Project(String),
    Settings,
    Quit,
}

// ── Public API ────────────────────────────
/// Whether an argument is one of the menu's.
pub fn is_pick(arg: &str) -> bool {
    arg.starts_with(PICK)
}

/// What a start with these arguments was for, when it came from the menu.
pub fn picked(args: impl IntoIterator<Item = String>) -> Option<Pick> {
    args.into_iter().find_map(|arg| match arg.strip_prefix(PICK)? {
        SETTINGS => Some(Pick::Settings),
        QUIT => Some(Pick::Quit),
        other => other.strip_prefix(PROJECT).map(|path| Pick::Project(path.into())),
    })
}

/// Shows these projects, each a name and its path, in the menu. A development run leaves it alone: its entries would
/// start that build from the installed app's button.
pub fn show<'a>(pinned: impl Iterator<Item = (&'a str, &'a str)>) {
    if !INSTALLED || !cfg!(windows) {
        return;
    }
    let pinned = pinned.map(|(name, path)| JumpItem::new(name, format!("{PICK}{PROJECT}{path}")).description(path));
    // Tasks, not a category of their own: Windows shows no categories while its "recently opened items" setting is off.
    let list = pinned
        .fold(JumpList::new(), JumpList::task)
        .task(JumpItem::new("Settings", format!("{PICK}{SETTINGS}")))
        .task(JumpItem::new("Quit Workstation", format!("{PICK}{QUIT}")));
    set_jump_list(list);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_start_from_the_menu_says_what_was_picked() {
        let picked = |args: &[&str]| picked(args.iter().map(ToString::to_string));
        assert_eq!(picked(&["--minimized"]), None);
        assert_eq!(picked(&["--pick=settings"]), Some(Pick::Settings));
        assert_eq!(picked(&["--minimized", "--pick=quit"]), Some(Pick::Quit));
        let project = Pick::Project("games/godot/swamp/".into());
        assert_eq!(picked(&["--pick=project:games/godot/swamp/"]), Some(project));
        assert_eq!(picked(&["--pick=nonsense"]), None);
    }
}
