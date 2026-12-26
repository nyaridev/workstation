//! Config: where the app keeps its settings and the workstation list.

// ── Imports ───────────────────────────────
use std::env;
use std::path::PathBuf;

// ── Constants ─────────────────────────────
/// The app's id, which also names its config folder. Every version used the same one, so settings carry over.
pub const ID: &str = "com.nyaridev.workstation";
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

// ── Public API ────────────────────────────
/// The folder with `settings.json` and `workstations.json`.
pub fn dir() -> PathBuf {
    let mut args = env::args_os().skip_while(|arg| arg != DATA_DIR).skip(1);
    let asked = args.next().map(PathBuf::from);
    // Without a home there's nowhere of the user's own to save; the folder of this run at least works.
    asked.or_else(|| Some(app_data()?.join(ID))).unwrap_or_else(|| PathBuf::from(ID))
}
