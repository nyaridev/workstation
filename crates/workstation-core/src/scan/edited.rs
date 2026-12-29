//! Edited: when each project was last edited, as the newest change time of any file in its folder, skipping folders
//! of dependencies and generated files. Read only for "Sort by last edited", never during the scan.

// ── Imports ───────────────────────────────
use crate::paths::folder_of;
use crate::walk::walk;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

// ── Constants ─────────────────────────────
/// Folders of dependencies, builds and caches: what changes there isn't the user's editing.
const SKIP: [&str; 16] = [
    ".git",
    "node_modules",
    "target",
    "dist",
    "build",
    "out",
    ".venv",
    "venv",
    "__pycache__",
    ".godot",
    ".import",
    "Library",
    "Temp",
    "obj",
    ".next",
    ".cache",
];

// ── Public API ────────────────────────────
/// When each of these projects (paths from the workstation root) was last edited, in Unix seconds. Paths that aren't
/// folders in the workstation, and empty folders, are left out. Links (and Windows junctions) aren't followed.
pub fn last_edited(root: &Path, paths: &[String]) -> HashMap<String, u64> {
    let folders = paths.iter().filter_map(|path| Some((folder_of(root, path).ok()?, path))).collect();
    let walked = walk(folders, |(folder, project), more, newest: &mut HashMap<&String, u64>| {
        for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() {
                if !SKIP.contains(&entry.file_name().to_string_lossy().as_ref()) {
                    more.push((entry.path(), project));
                }
            } else if kind.is_file()
                && let Ok(changed) = entry.metadata().and_then(|m| m.modified())
                && let Ok(changed) = changed.duration_since(UNIX_EPOCH)
            {
                let last = newest.entry(project).or_default();
                *last = changed.as_secs().max(*last);
            }
        }
    });
    let mut edited = HashMap::new();
    for (project, changed) in walked.into_iter().flatten() {
        let last = edited.entry(project.clone()).or_default();
        *last = changed.max(*last);
    }
    edited
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Temp;
    use std::fs::File;
    use std::time::{Duration, SystemTime};

    #[test]
    fn takes_the_newest_file_outside_dependency_folders() {
        let temp = Temp::new();
        let at = |path: &str, secs: u64| {
            temp.file(path, "x");
            let file = File::options().write(true).open(temp.0.join(path)).unwrap();
            file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(secs)).unwrap();
        };
        at("tool/README.md", 1_000);
        at("tool/src/deep/main.rs", 2_000);
        at("tool/node_modules/pkg/index.js", 9_000);
        at("tool/target/debug/tool.exe", 9_000);
        at("other/notes.md", 500);
        temp.dir("empty");

        let found = last_edited(&temp.0, &["tool/", "other/", "empty/", "../out/"].map(String::from));
        assert_eq!(found.get("tool/"), Some(&2_000), "node_modules and target don't count");
        assert_eq!(found.get("other/"), Some(&500));
        assert_eq!(found.len(), 2, "an empty folder and a path outside the workstation have no time");
    }
}
