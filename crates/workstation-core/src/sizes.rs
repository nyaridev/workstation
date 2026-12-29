//! Sizes: how much a workstation and each of its projects hold on the disk, dependencies and builds included. It looks at
//! every file, so it's run only when asked for, never during a scan.

// ── Imports ───────────────────────────────
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::walk::walk;

// ── Types ─────────────────────────────────
/// How many bytes the files hold.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sizes {
    /// The whole workstation, what's in no project included.
    pub total: u64,
    /// By the project's path, with the projects inside it.
    pub projects: HashMap<String, u64>,
}

// ── Public API ────────────────────────────
/// Adds up the files of the workstation at `root` and of the projects at `paths` in it.
// shortcut: a file with several hard links (pnpm's store) counts once for each; count by file id if that misleads.
pub fn measure(root: &Path, paths: &[String]) -> Sizes {
    let starts: HashMap<PathBuf, usize> = paths.iter().enumerate().map(|(i, path)| (root.join(path), i)).collect();
    // The bytes of each project's own files, and last those in none.
    let mut own = vec![0; paths.len() + 1];
    let walked = walk(vec![(root.to_path_buf(), None)], |(folder, project), more, bytes: &mut HashMap<usize, u64>| {
        // One that can't be read counts as empty: the rest still says where the space went.
        for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
            // Links, Windows junctions among them, are neither: what they lead to is counted where it is.
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() {
                let path = entry.path();
                let project = starts.get(&path).copied().or(project);
                more.push((path, project));
            } else if kind.is_file() {
                *bytes.entry(project.unwrap_or(paths.len())).or_default() += entry.metadata().map_or(0, |m| m.len());
            }
        }
    });
    for (project, bytes) in walked.into_iter().flatten() {
        own[project] += bytes;
    }
    let of = |path: &String| paths.iter().zip(&own).filter(|(p, _)| p.starts_with(path.as_str())).map(|(_, n)| n).sum();
    Sizes { total: own.iter().sum(), projects: paths.iter().map(|path| (path.clone(), of(path))).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Temp;

    #[test]
    fn a_project_counts_what_is_inside_it_and_the_workstation_everything() {
        let temp = Temp::new();
        temp.file("notes.txt", "12345");
        temp.file("frameworks/kit/readme.md", "123");
        temp.file("frameworks/kit/gui/src/deep/main.rs", "1234567");
        temp.file("frameworks/kit-two/a", "1");
        temp.dir("tools/empty");
        let paths = ["frameworks/kit/", "frameworks/kit/gui/", "frameworks/kit-two/", "tools/empty/", "tools/gone/"];
        let sizes = measure(&temp.0, &paths.map(String::from));
        assert_eq!(paths.map(|path| sizes.projects[path]), [10, 7, 1, 0, 0]);
        assert_eq!(sizes.total, 16);
    }

    #[test]
    fn what_a_link_leads_to_is_not_counted() {
        let temp = Temp::new();
        temp.file("elsewhere/big", "1234567890");
        temp.file("ws/tools/rename/a", "12");
        temp.link("elsewhere", "ws/tools/rename/linked");
        let sizes = measure(&temp.0.join("ws"), &["tools/rename/".into()]);
        assert_eq!((sizes.total, sizes.projects["tools/rename/"]), (2, 2));
    }
}
