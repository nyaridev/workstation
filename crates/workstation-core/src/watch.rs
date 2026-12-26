//! Watch: watches a workstation and reports once changes that can alter its project list have settled.

// ── Imports ───────────────────────────────
use crate::scan;
use notify_debouncer_full::notify::event::ModifyKind;
use notify_debouncer_full::notify::{Config, EventKind, RecommendedWatcher, RecursiveMode};
use notify_debouncer_full::{DebounceEventResult, Debouncer, NoCache, new_debouncer_opt};
use std::path::Path;
use std::time::Duration;

// ── Constants ─────────────────────────────
/// How long changes must settle before the list rescans.
const SETTLE: Duration = Duration::from_millis(500);

// ── Types ─────────────────────────────────
// No file-ID cache: on Windows the default one walks the whole workstation (every node_modules) at start.
type Running = Debouncer<RecommendedWatcher, NoCache>;

/// A running watch; dropping it stops it.
pub struct Watch(#[allow(dead_code)] Running);

// ── Public API ────────────────────────────
/// Watches `root` and calls `on_change` once per settled batch of changes that can alter the project list, and when the
/// system lost track of what changed (too much at once, or the folder went away).
pub fn watch(root: &Path, on_change: impl Fn() + Send + 'static) -> Result<Watch, String> {
    // FSEvents reports resolved paths (/private/var/… for /var/…): match events against the resolved root.
    #[cfg(target_os = "macos")]
    let watched = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    #[cfg(not(target_os = "macos"))]
    let watched = root.to_path_buf();
    let handler = move |result: DebounceEventResult| {
        let Ok(events) = result else { return on_change() };
        let counts = events.iter().any(|event| {
            if event.need_rescan() {
                return true;
            }
            let structural = matches!(
                event.kind,
                EventKind::Create(_) | EventKind::Remove(_) | EventKind::Modify(ModifyKind::Name(_))
            );
            event.paths.iter().any(|path| scan::affects_projects(&watched, path, structural))
        });
        if counts {
            on_change();
        }
    };
    let mut debouncer = new_debouncer_opt(SETTLE, None, handler, NoCache, Config::default())
        .map_err(|e| format!("Can't watch for changes: {e}"))?;
    debouncer.watch(root, RecursiveMode::Recursive).map_err(|e| format!("Can't watch {}: {e}", root.display()))?;
    Ok(Watch(debouncer))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Temp;
    use std::sync::mpsc;

    const WAIT: Duration = Duration::from_secs(3);

    #[test]
    fn reports_new_projects_but_not_work_inside_them() {
        let temp = Temp::new();
        temp.dir("games/roblox/fish-dive");
        let (sender, changes) = mpsc::channel();
        let _watch = watch(&temp.0, move || sender.send(()).unwrap()).unwrap();
        // FSEvents can still report the folders made just before watching began: let those settle first.
        while changes.recv_timeout(SETTLE * 3).is_ok() {}

        temp.file("games/roblox/fish-dive/game/src/main.lua", "print('hi')");
        temp.dir("games/roblox/fish-dive/node_modules/pkg");
        assert!(changes.recv_timeout(SETTLE * 3).is_err(), "work inside a project triggered a rescan");

        temp.dir("games/roblox/sky-race");
        assert!(changes.recv_timeout(WAIT).is_ok(), "a new game didn't trigger a rescan");

        temp.file("games/roblox/fish-dive/.workstation", "{}");
        assert!(changes.recv_timeout(WAIT).is_ok(), "editing a .workstation didn't trigger a rescan");
    }
}
