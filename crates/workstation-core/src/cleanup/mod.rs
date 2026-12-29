//! Cleanup: finds what can be removed from a workstation without losing work, by a list of rules the user can change, and
//! moves it to the system's Recycle Bin. Only that takes anything away, and only what the user picked.

mod find;
mod rules;

// ── Imports ───────────────────────────────
use std::path::Path;

use crate::paths;

pub use find::{Item, Warning, find};
pub use rules::{Rule, checked_name, rules};

// ── Private helpers ───────────────────────
/// Why something couldn't be moved: the usual reasons in plain words, any other as the system has it.
fn said(path: &str, error: &str) -> String {
    if error.contains("in use by another process") {
        format!("{path} is in use. Close what has it open, then try again.")
    } else if error.contains("too large for the Recycle Bin") {
        format!("{path} is too large for the Recycle Bin.")
    } else {
        format!("{path}: {error}")
    }
}

// ── Public API ────────────────────────────
/// Moves an item found in the workstation at `root` to the Recycle Bin.
pub fn remove(root: &Path, item: &Item) -> Result<(), String> {
    let full = root.join(&item.path);
    if item.path.is_empty() || !paths::safe(root, Path::new(&item.path)) || !full.exists() {
        return Err(format!("{} isn't there any more.", item.path));
    }
    if find::changed(&full, item) {
        return Err(format!("{} has changed since the search. Search again first.", item.path));
    }
    trash::delete(&full).map_err(|error| said(&item.path, &error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Temp;

    #[test]
    fn nothing_outside_the_workstation_is_removed() {
        let temp = Temp::new();
        temp.dir("ws/tools");
        temp.dir("_dump");
        temp.link("_dump", "ws/tools/_dump");
        for path in ["", "../_dump/", "tools/_dump/", "tools/missing/"] {
            let item = Item { path: path.into(), ..Item::default() };
            assert!(remove(&temp.0.join("ws"), &item).is_err(), "{path}");
        }
        assert!(temp.0.join("_dump").is_dir());
    }
}
