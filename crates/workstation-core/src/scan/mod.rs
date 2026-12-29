//! Scan: the workstation's projects: every folder with a `.workstation` file, and every folder where the place rules
//! say a project lives. One of those without a file is unregistered.

// ── Imports ───────────────────────────────
mod edited;
mod format;
mod layout;
mod registry;
mod stack;

use crate::paths::{folder_of, path_key, same_path};
pub use edited::last_edited;
pub use layout::affects_projects;
pub use registry::{Entry, FILE_NAME, KINDS, STATUSES, add as register, is_tag, set_tags};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;

// ── Constants ─────────────────────────────
/// A folder with one of these has its own docs or agent rules, so it's worth showing inside its project.
const IMPORTANT: [&str; 2] = ["README.md", "AGENTS.md"];

// ── Types ─────────────────────────────────
/// A folder inside a project worth showing on its own: a repo, or one with its own README or AGENTS.md.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    /// From the workstation root, forward slashes, trailing slash.
    pub path: String,
    pub name: String,
    pub repo: bool,
}

/// One piece of a milestone ("M1a" under "M1").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    pub name: String,
    pub done: bool,
    /// A short line on what it covers; None without one.
    pub description: Option<String>,
}

/// One milestone of a track.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Milestone {
    pub name: String,
    /// With `steps`, whether all of them are done; their file has no `done` of its own.
    #[serde(default)]
    pub done: bool,
    /// A short line on what it covers; None without one.
    pub description: Option<String>,
    /// The pieces it's split into, in order; empty for most.
    #[serde(default)]
    pub steps: Vec<Step>,
}

/// One plan of a project ("Server"), from its file's `tracks`: its milestones in order, where the first not done is the
/// one being worked on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub name: String,
    pub description: String,
    pub milestones: Vec<Milestone>,
}

/// A project as the UI sees it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    /// From the workstation root, forward slashes, trailing slash.
    pub path: String,
    pub name: String,
    pub kind: String,
    pub archived: bool,
    pub stack: Vec<String>,
    pub owner: Option<String>,
    /// Empty for unregistered projects.
    pub status: String,
    pub description: String,
    pub tags: Vec<String>,
    pub notes: Option<String>,
    /// False when the folder has no `.workstation`.
    pub registered: bool,
    /// True when the project's folder is a git repo itself; a game home isn't (its repo is `game/`), nor is a suite.
    pub repo: bool,
    /// Important folders inside a project that isn't a repo itself (a game home's `game/` and `docs/`); folders that
    /// are projects of their own (a suite's repos) aren't repeated here.
    pub folders: Vec<Folder>,
    /// Its plans; empty when it has none.
    pub tracks: Vec<Track>,
    /// What's wrong with its `.workstation`, each with its place in the file. Empty when it's right or there's none.
    pub problems: Vec<String>,
}

/// Every project of a workstation.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Scan {
    pub projects: Vec<Project>,
}

// ── Private helpers ───────────────────────
fn from_entry(entry: &Entry) -> Project {
    Project {
        path: entry.path.clone(),
        name: entry.name.clone(),
        kind: entry.kind.clone(),
        archived: entry.path.starts_with("archive/"),
        stack: entry.stack.clone(),
        owner: entry.owner.clone(),
        status: entry.status.clone(),
        description: entry.description.clone(),
        tags: entry.tags.clone(),
        notes: entry.notes.clone(),
        registered: true,
        repo: false,
        folders: Vec::new(),
        tracks: entry.tracks.clone(),
        problems: entry.problems.clone(),
    }
}

fn folder_name(path: &str) -> String {
    path.trim_end_matches('/').rsplit('/').next().unwrap_or(path).to_string()
}

fn unregistered(found: &layout::Found) -> Project {
    Project {
        path: found.path.clone(),
        name: folder_name(&found.path),
        kind: found.kind.to_string(),
        archived: found.archived,
        stack: Vec::new(),
        owner: None,
        status: String::new(),
        description: String::new(),
        tags: Vec::new(),
        notes: None,
        registered: false,
        repo: false,
        folders: Vec::new(),
        tracks: Vec::new(),
        problems: Vec::new(),
    }
}

// The important folders one level inside a project that isn't a repo: repos, and folders with their own docs or rules.
// Hidden (`.agents/`) and support (`_sdk/`) folders, and folders that are projects themselves (`projects`, by
// `path_key`), are left out.
fn folders(root: &Path, project: &str, projects: &HashSet<String>) -> Vec<Folder> {
    let dir = root.join(project);
    let Ok(read) = std::fs::read_dir(&dir) else { return Vec::new() };
    if dir.join(".git").exists() {
        return Vec::new();
    }
    let mut folders: Vec<Folder> = read
        .flatten()
        .filter(|e| crate::paths::plain(&e.path()) && e.path().is_dir())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let inner = e.path();
            let repo = inner.join(".git").exists();
            let important = repo || IMPORTANT.iter().any(|file| inner.join(file).is_file());
            let path = format!("{project}{name}/");
            let shown = important && !name.starts_with(['.', '_']) && !projects.contains(&path_key(&path));
            shown.then_some(Folder { path, name, repo })
        })
        .collect();
    folders.sort_by(|a, b| a.name.cmp(&b.name));
    folders
}

// ── Public API ────────────────────────────
/// Every project of the workstation at `root`, sorted by path. Never fails: an incorrect `.workstation` still
/// counts as its folder's file, with what's wrong in the project's `problems`.
pub fn scan(root: &Path) -> Scan {
    let found = layout::find_projects(root);
    let mut projects: Vec<Project> = registry::read(root).iter().map(from_entry).collect();
    // What an incorrect file leaves out, its place says.
    for project in projects.iter_mut().filter(|p| !p.problems.is_empty()) {
        if project.name.is_empty() {
            project.name = folder_name(&project.path);
        }
        if project.kind.is_empty() {
            let place = found.iter().find(|f| same_path(&f.path, &project.path));
            project.kind = place.map(|f| f.kind.to_string()).unwrap_or_default();
        }
    }
    let mut paths: HashSet<String> = projects.iter().map(|p| path_key(&p.path)).collect();
    projects.extend(found.iter().filter(|f| paths.insert(path_key(&f.path))).map(unregistered));
    projects.sort_by(|a, b| a.path.cmp(&b.path));
    for project in &mut projects {
        project.repo = root.join(&project.path).join(".git").exists();
        project.folders = folders(root, &project.path, &paths);
    }
    Scan { projects }
}

/// A guess at a project's stack from the files in its folder, for the Register form.
pub fn guess_stack(root: &Path, path: &str) -> Result<Vec<String>, String> {
    Ok(stack::guess(&folder_of(root, path)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Temp;

    fn flags(scan: &Scan) -> Vec<(&str, bool)> {
        scan.projects.iter().map(|p| (p.path.as_str(), p.registered)).collect()
    }

    #[test]
    fn merges_files_and_places_with_flags() {
        let temp = Temp::new();
        temp.file(
            "games/roblox/fish-dive/.workstation",
            r#"{ "name": "Fish Dive", "kind": "game", "stack": [], "owner": null, "status": "planning",
                "description": "Dive deeper.", "tags": ["roblox"] }"#,
        );
        temp.dir("tools/rename");
        temp.file("sandbox/kept/.workstation", r#"{ "name": "Kept", "kind": "tool" }"#);
        let scan = scan(&temp.0);
        assert_eq!(
            flags(&scan),
            vec![("games/roblox/fish-dive/", true), ("sandbox/kept/", true), ("tools/rename/", false)]
        );
        assert_eq!(scan.projects[0].tags, vec!["roblox"]);
        assert_eq!(scan.projects[2].name, "rename");
    }

    #[test]
    fn homes_and_suites_list_their_important_folders() {
        let temp = Temp::new();
        temp.dir("games/godot/swamp/game/.git");
        temp.file("games/godot/swamp/wiki/AGENTS.md", "");
        temp.file("games/godot/swamp/docs/README.md", "");
        temp.dir("games/godot/swamp/builds");
        temp.file("games/godot/swamp/.agents/README.md", "");
        temp.dir("frameworks/kit/kit-core/.git");
        temp.file("frameworks/kit/notes/README.md", "");
        temp.dir("tools/rename/.git");
        temp.file("tools/rename/docs/README.md", "");
        let scan = scan(&temp.0);
        let folders = |path: &str| -> Vec<(String, bool)> {
            let project = scan.projects.iter().find(|p| p.path == path).unwrap();
            project.folders.iter().map(|f| (f.path.clone(), f.repo)).collect()
        };
        assert_eq!(
            folders("games/godot/swamp/"),
            [
                ("games/godot/swamp/docs/".to_string(), false),
                ("games/godot/swamp/game/".to_string(), true),
                ("games/godot/swamp/wiki/".to_string(), false),
            ]
        );
        assert_eq!(folders("frameworks/kit/"), [("frameworks/kit/notes/".to_string(), false)], "repos are projects");
        assert!(folders("tools/rename/").is_empty(), "a repo's own folders aren't listed");
        let repo = |path: &str| scan.projects.iter().find(|p| p.path == path).unwrap().repo;
        assert!(repo("tools/rename/"));
        assert!(!repo("games/godot/swamp/"), "a game home's repo is game/, not the home");
    }

    #[test]
    fn an_incorrect_file_still_counts_and_says_what_is_wrong() {
        let temp = Temp::new();
        temp.file("tools/rename/.workstation", "{ nope");
        temp.file(
            "tools/sort/.workstation",
            r#"{ "name": "Sort", "kind": "tool", "status": "new", "milestones": [] }"#,
        );
        temp.dir("tools/zeta");
        let scan = scan(&temp.0);
        assert_eq!(flags(&scan), vec![("tools/rename/", true), ("tools/sort/", true), ("tools/zeta/", false)]);
        let [rename, sort, zeta] = &scan.projects[..] else { panic!("three projects") };
        assert_eq!((rename.name.as_str(), rename.kind.as_str()), ("rename", "tool"));
        assert!(rename.problems[0].starts_with("the file isn't valid JSON"), "{}", rename.problems[0]);
        assert_eq!((sort.name.as_str(), sort.status.as_str()), ("Sort", ""));
        assert!(sort.problems.contains(&"\"milestones\" isn't a known field".to_string()), "{:?}", sort.problems);
        assert!(zeta.problems.is_empty(), "one without a file isn't incorrect");
    }

    #[test]
    fn a_milestone_with_steps_is_done_when_they_all_are() {
        let temp = Temp::new();
        temp.file(
            "tools/rename/.workstation",
            r#"{ "name": "Rename", "kind": "tool", "stack": [], "owner": null, "status": "planning", "tags": [],
                "description": "Renames files.", "tracks": [{ "name": "App", "description": "The window.", "milestones": [
                { "name": "M1", "steps": [{ "name": "M1a", "done": true, "description": "Parser." }, { "name": "M1b", "done": true }] },
                { "name": "M2", "steps": [{ "name": "M2a", "done": true }, { "name": "M2b", "done": false }] },
                { "name": "M3", "done": true }
            ] }] }"#,
        );
        let scan = scan(&temp.0);
        assert!(scan.projects[0].problems.is_empty(), "{:?}", scan.projects[0].problems);
        let track = &scan.projects[0].tracks[0];
        assert_eq!((track.name.as_str(), track.description.as_str()), ("App", "The window."));
        let seen: Vec<_> = track.milestones.iter().map(|m| (m.name.as_str(), m.done, m.steps.len())).collect();
        assert_eq!(seen, [("M1", true, 2), ("M2", false, 2), ("M3", true, 0)]);
        assert_eq!(track.milestones[0].steps[0].description.as_deref(), Some("Parser."));
    }
}
