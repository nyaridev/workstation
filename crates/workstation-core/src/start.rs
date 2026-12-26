//! Start: the choices around starting with the system that don't need a window: what the installer left, and what to do
//! with the start entry.

// ── Imports ───────────────────────────────
use std::fs;
use std::path::Path;

// ── Constants ─────────────────────────────
/// The argument the system starts Workstation with: open minimized.
pub const MINIMIZED: &str = "--minimized";
/// Where the Windows installer leaves its "Start Workstation with Windows" box: `1` or `0`.
const CHOICE_FILE: &str = "start-with-system";

// ── Types ─────────────────────────────────
/// What to do with the start entry when the app starts.
#[derive(Debug, PartialEq)]
pub struct Plan {
    /// Whether the entry should be on.
    pub on: bool,
    /// The installer chose: save `on` as the preference.
    pub save: bool,
    /// Make the entry match `on`.
    pub sync: bool,
}

// ── Public API ────────────────────────────
/// The installer's choice, if an install left one since the last start: read once, then removed.
pub fn take_installer_choice(config: &Path) -> Option<bool> {
    let file = config.join(CHOICE_FILE);
    let choice = fs::read_to_string(&file).ok()?;
    fs::remove_file(&file).ok()?;
    match choice.trim() {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}

/// The installer's choice wins once; otherwise an entry the preference wants is put back, and never removed.
pub fn plan(preference: bool, installer: Option<bool>) -> Plan {
    match installer {
        Some(on) => Plan { on, save: true, sync: true },
        None => Plan { on: preference, save: false, sync: preference },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Temp;

    #[test]
    fn the_installer_choice_is_taken_once() {
        let temp = Temp::new();
        assert_eq!(take_installer_choice(&temp.0), None);
        for (text, choice) in [("1", Some(true)), ("0\r\n", Some(false)), ("maybe", None)] {
            temp.file(CHOICE_FILE, text);
            assert_eq!(take_installer_choice(&temp.0), choice, "{text}");
            assert_eq!(take_installer_choice(&temp.0), None, "it's gone after that");
        }
    }

    #[test]
    fn the_installer_choice_wins_and_a_wanted_entry_is_put_back() {
        assert_eq!(plan(false, Some(true)), Plan { on: true, save: true, sync: true });
        assert_eq!(plan(true, Some(false)), Plan { on: false, save: true, sync: true });
        assert_eq!(plan(true, None), Plan { on: true, save: false, sync: true });
        assert_eq!(plan(false, None), Plan { on: false, save: false, sync: false });
    }
}
