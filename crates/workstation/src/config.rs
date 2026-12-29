//! Config: where the app keeps its settings and the workstation list, and whether this is an installed build.

// ── Imports ───────────────────────────────
use std::env;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;

use crate::system::taskbar;

// ── Constants ─────────────────────────────
/// The app's id, which also names its config folder. Every version used the same one, so settings carry over. A build for
/// trying the installer takes another, to stay apart from the user's own copy.
pub const ID: &str = match option_env!("WORKSTATION_TEST_ID") {
    Some(id) => id,
    None => "com.nyaridev.workstation",
};
/// A build made for an installer (the `installed` feature). Any other never updates or touches what starts with the
/// system.
pub const INSTALLED: bool = cfg!(feature = "installed");
/// Keeps the settings in another folder, for tests: `--data-dir C:/path/to/folder`.
const DATA_DIR: &str = "--data-dir";

// ── Private helpers ───────────────────────
// The folder apps keep their settings in.
fn app_data() -> Option<PathBuf> {
    let home = || env::home_dir();
    if cfg!(target_os = "windows") {
        env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        Some(home()?.join("Library/Application Support"))
    } else {
        let set = env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|dir| dir.is_absolute());
        set.or_else(|| Some(home()?.join(".config")))
    }
}

fn asked() -> Option<PathBuf> {
    env::args_os().skip_while(|arg| arg != DATA_DIR).nth(1).map(PathBuf::from)
}

// ── Public API ────────────────────────────
/// The folder with `settings.json` and `workstations.json`.
pub fn dir() -> PathBuf {
    // Without a home there's nowhere of the user's own to save; the folder of this run at least works.
    asked().or_else(|| Some(app_data()?.join(ID))).unwrap_or_else(|| PathBuf::from(ID))
}

/// Names the one copy that may run at a time: one for each data folder, so a test runs beside the user's own.
pub fn instance() -> String {
    let Some(folder) = asked() else { return ID.into() };
    let mut hash = DefaultHasher::new();
    folder.hash(&mut hash);
    format!("{ID}.t{:x}", hash.finish())
}

/// The arguments meant for Rune (`--scene`, `--snap`…): all but the app's own.
pub fn others() -> Vec<String> {
    let mut args = env::args().skip(1);
    let mut others = Vec::new();
    while let Some(arg) = args.next() {
        if arg == DATA_DIR {
            args.next();
        } else if arg != workstation_core::start::MINIMIZED && !taskbar::is_pick(&arg) {
            others.push(arg);
        }
    }
    others
}
