//! Registry: each project's `.workstation` file (format: `docs/workstation-file.md`), found by walking the workstation
//! a few levels deep. A project's path is where its file is, so the file has none. A file in any other form than the documented one
//! still counts as its project's, with what's wrong, and is never written to.

// ── Imports ───────────────────────────────
use super::layout::SKIP;
use super::{Track, format};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Component, Path};

// ── Constants ─────────────────────────────
/// A project's own file, in its main folder; at the workstation root it marks the workstation.
pub const FILE_NAME: &str = ".workstation";
/// How many folder levels below the root a project can sit. The deepest place is a suite repo in a group,
/// `frameworks/<suite>/<group>/<repo>/`; most are 2 or 3 (`games/<engine>/<game>/`). Under `archive/`, one more.
pub const MAX_DEPTH: usize = 4;
/// The longest line written, unless a single text is longer.
const WIDTH: usize = 120;
/// The allowed `kind` values, as `scan-projects.ps1` checks them.
pub const KINDS: [&str; 11] =
    ["game", "mod", "emulator", "app", "tool", "framework", "suite", "asset-pack", "research", "idea", "external"];
/// The allowed `status` values, from first idea to done.
pub const STATUSES: [&str; 9] = [
    "concept",
    "planning",
    "researching",
    "prototyping",
    "in-development",
    "released",
    "maintained",
    "complete",
    "on-hold",
];

// ── Types ─────────────────────────────────
/// One project's `.workstation`, in the documented key order.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    #[serde(default)]
    pub name: String,
    /// Where the file is, from the workstation root (`tools/rename/`); never written into the file.
    #[serde(default, skip_serializing)]
    pub path: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub stack: Vec<String>,
    #[serde(default)]
    pub owner: Option<String>,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Its plans; the app only reads them.
    #[serde(default, skip_serializing)]
    pub tracks: Vec<Track>,
    /// What's wrong with the file. It has no tracks then, and only the rest that can be read.
    #[serde(skip)]
    pub problems: Vec<String>,
}

// ── Private helpers ───────────────────────
// The project folders below `rel` holding a `.workstation`, `depth` levels down at most. Support (`_meta/`) and
// skipped folders aren't looked into, nor are repos (a project's repo holds no other project) or links.
fn walk(root: &Path, rel: &str, depth: usize, out: &mut Vec<String>) {
    let Ok(read) = fs::read_dir(root.join(rel)) else { return };
    for entry in read.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !entry.file_type().is_ok_and(|t| t.is_dir())
            || !crate::paths::plain(&entry.path())
            || name.starts_with('_')
            || SKIP.contains(&name.as_str())
        {
            continue;
        }
        let path = format!("{rel}{name}/");
        let dir = entry.path();
        if dir.join(FILE_NAME).is_file() {
            out.push(path.clone());
        }
        let below = if rel.is_empty() && name == "archive" { depth } else { depth - 1 };
        if below > 0 && !dir.join(".git").exists() {
            walk(root, &path, below, out);
        }
    }
}

fn file_of(root: &Path, path: &str) -> std::path::PathBuf {
    root.join(path).join(FILE_NAME)
}

fn json_of(root: &Path, path: &str) -> Result<Value, String> {
    if !crate::paths::plain(&file_of(root, path)) {
        return Err("the file is a link, so it isn't read".into());
    }
    let text = fs::read_to_string(file_of(root, path)).map_err(|e| format!("the file can't be read: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("the file isn't valid JSON ({e})"))
}

// What a file that isn't right still says for sure, so its project keeps its place in the list.
fn salvage(file: &Value) -> Entry {
    let text = |key: &str| file[key].as_str().unwrap_or_default().trim().to_string();
    let one_of = |key: &str, allowed: &[&str]| Some(text(key)).filter(|s| allowed.contains(&s.as_str()));
    Entry {
        name: text("name"),
        kind: one_of("kind", &KINDS).unwrap_or_default(),
        status: one_of("status", &STATUSES).unwrap_or_default(),
        description: text("description"),
        ..Entry::default()
    }
}

// One project's file as an entry, its path set from where it is.
fn read_one(root: &Path, path: &str) -> Entry {
    let (file, mut problems) = match json_of(root, path) {
        Ok(file) => (file.clone(), format::problems(&file)),
        Err(problem) => (Value::Null, vec![problem]),
    };
    let mut entry = salvage(&file);
    if problems.is_empty() {
        match serde_json::from_value(file) {
            Ok(read) => entry = read,
            Err(e) => problems.push(format!("the file can't be read: {e}")),
        }
    }
    for milestone in entry.tracks.iter_mut().flat_map(|track| &mut track.milestones) {
        milestone.done |= !milestone.steps.is_empty() && milestone.steps.iter().all(|step| step.done);
    }
    Entry { path: path.to_string(), problems, ..entry }
}

// Writes `value` as a project's file: through a temp file and a rename, so a crash never leaves half of one.
fn write(root: &Path, path: &str, value: &Value) -> Result<(), String> {
    let mut text = String::new();
    print(&mut text, value, 0);
    text.push('\n');
    let file = file_of(root, path);
    let temp = file.with_extension("tmp");
    // Refuses to run over another save's temp file: other tools write these files too.
    fs::File::create_new(&temp)
        .and_then(|mut made| {
            made.write_all(text.as_bytes())?;
            drop(made);
            // Left behind, it would block the next save.
            fs::rename(&temp, &file).inspect_err(|_| drop(fs::remove_file(&temp)))
        })
        .map_err(|e| format!("Can't save {path}{FILE_NAME}: {e}"))
}

// A milestone or step on one line, when it's short enough for one.
fn one_line(value: &Value, indent: usize) -> Option<String> {
    let map = value.as_object().filter(|map| indent > 0 && !map.values().any(|v| v.is_object() || v.is_array()))?;
    let items: Vec<String> = map.iter().map(|(key, item)| format!("{}: {item}", Value::from(key.as_str()))).collect();
    let line = format!("{{ {} }}", items.join(", "));
    (!map.is_empty() && indent + line.chars().count() < WIDTH).then_some(line)
}

// Pretty-prints like a hand-written file: two-space indent, lists of plain values and short objects on one line.
fn print(out: &mut String, value: &Value, indent: usize) {
    let pad = |out: &mut String, n: usize| out.push_str(&" ".repeat(n));
    if let Some(line) = one_line(value, indent) {
        return out.push_str(&line);
    }
    match value {
        Value::Object(map) if !map.is_empty() => {
            out.push_str("{\n");
            for (i, (key, item)) in map.iter().enumerate() {
                pad(out, indent + 2);
                out.push_str(&Value::from(key.as_str()).to_string());
                out.push_str(": ");
                print(out, item, indent + 2);
                out.push_str(if i + 1 < map.len() { ",\n" } else { "\n" });
            }
            pad(out, indent);
            out.push('}');
        }
        Value::Array(items) if items.iter().any(|item| item.is_object() || item.is_array()) => {
            out.push_str("[\n");
            for (i, item) in items.iter().enumerate() {
                pad(out, indent + 2);
                print(out, item, indent + 2);
                out.push_str(if i + 1 < items.len() { ",\n" } else { "\n" });
            }
            pad(out, indent);
            out.push(']');
        }
        Value::Array(items) => {
            let inline: Vec<String> = items.iter().map(Value::to_string).collect();
            out.push_str(&format!("[{}]", inline.join(", ")));
        }
        other => out.push_str(&other.to_string()),
    }
}

/// Whether `tag` is a proper one: lowercase kebab-case (`co-op`).
pub fn is_tag(tag: &str) -> bool {
    !tag.is_empty()
        && tag
            .split('-')
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))
}

fn check_tags(tags: &[String]) -> Result<(), String> {
    match tags.iter().find(|tag| !is_tag(tag)) {
        Some(bad) => Err(format!("\"{bad}\" isn't a tag: use lowercase letters, digits and dashes (co-op).")),
        None => Ok(()),
    }
}

// The documented form of a project path: forward slashes, a trailing slash, nothing that leaves the workstation.
fn normalize_path(path: &str) -> Result<String, String> {
    let path = path.trim().replace('\\', "/");
    let inside = !path.is_empty() && Path::new(&path).components().all(|c| matches!(c, Component::Normal(_)));
    if !inside {
        return Err(format!("\"{path}\" isn't a project path inside the workstation."));
    }
    Ok(format!("{}/", path.trim_end_matches('/')))
}

// ── Public API ────────────────────────────
/// Every project's `.workstation` under `root`, sorted by path.
pub fn read(root: &Path) -> Vec<Entry> {
    let mut paths = Vec::new();
    walk(root, "", MAX_DEPTH, &mut paths);
    paths.sort();
    paths.iter().map(|path| read_one(root, path)).collect()
}

/// Writes a `.workstation` into a project folder that has none.
pub fn add(root: &Path, mut entry: Entry) -> Result<(), String> {
    entry.path = normalize_path(&entry.path)?;
    entry.name = entry.name.trim().to_string();
    entry.description = entry.description.trim().to_string();
    if entry.name.is_empty() || entry.description.is_empty() {
        return Err("A project needs a name and a one-sentence description.".to_string());
    }
    let value = serde_json::to_value(&entry).map_err(|e| e.to_string())?;
    if let Some(problem) = format::problems(&value).first() {
        return Err(format!("It can't be saved like this: {problem}."));
    }
    if !crate::paths::safe(root, &Path::new(&entry.path).join(FILE_NAME)) || !root.join(&entry.path).is_dir() {
        return Err(format!("{} isn't a folder in this workstation.", entry.path));
    }
    if file_of(root, &entry.path).exists() {
        return Err(format!("{} already has a {FILE_NAME}.", entry.path));
    }
    write(root, &entry.path, &value)
}

/// Replaces the tags in the `.workstation` of the project at `path`.
pub fn set_tags(root: &Path, path: &str, tags: Vec<String>) -> Result<(), String> {
    check_tags(&tags)?;
    let path = normalize_path(path)?;
    if !crate::paths::safe(root, &Path::new(&path).join(FILE_NAME)) {
        return Err(format!("{path}{FILE_NAME} is a link, so it isn't changed."));
    }
    let text = match fs::read_to_string(file_of(root, &path)) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => return Err(format!("{path} has no {FILE_NAME}.")),
        Err(e) => return Err(format!("Can't read {path}{FILE_NAME}: {e}")),
    };
    let mut value: Value = serde_json::from_str(&text).map_err(|e| format!("{path}{FILE_NAME} can't be read: {e}"))?;
    if let Some(problem) = format::problems(&value).first() {
        return Err(format!("{path}{FILE_NAME} is incorrect, so it isn't changed: {problem}."));
    }
    value["tags"] = Value::from(tags);
    write(root, &path, &value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Temp;

    /// A file in the hand-written style.
    const SAMPLE: &str = r#"{
  "name": "Fish Dive",
  "kind": "game",
  "stack": ["Roblox", "ume"],
  "owner": null,
  "status": "planning",
  "description": "Dive deeper, catch rarer fish.",
  "tags": ["roblox"],
  "tracks": [
    {
      "name": "Game",
      "description": "What players get.",
      "milestones": [
        { "name": "M1 Diving", "done": true }
      ]
    }
  ]
}
"#;

    fn entry(path: &str) -> Entry {
        Entry {
            name: "Rename".into(),
            path: path.into(),
            kind: "tool".into(),
            stack: vec!["Rust".into()],
            owner: Some("local".into()),
            status: "prototyping".into(),
            description: "Renames files.".into(),
            tags: vec!["cli".into()],
            ..Entry::default()
        }
    }

    #[test]
    fn finds_files_a_few_levels_deep_and_reads_them() {
        let temp = Temp::new();
        temp.file("games/roblox/fish-dive/.workstation", SAMPLE);
        temp.file("frameworks/ume/group/inner/.workstation", "{}");
        temp.file("archive/frameworks/ume/group/old/.workstation", "{}");
        temp.file("frameworks/ume/group/inner/deeper/.workstation", "{}");
        temp.file("tools/rename/.git/HEAD", "");
        temp.file("tools/rename/docs/.workstation", "{}");
        temp.file("_meta/templates/x/.workstation", "{}");
        temp.file("apps/web/site/node_modules/x/.workstation", "{}");
        temp.file("ideas/broken/.workstation", "{ nope");
        temp.file(".workstation", "{}");

        let files = read(&temp.0);
        let paths: Vec<&str> = files.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(
            paths,
            [
                "archive/frameworks/ume/group/old/",
                "frameworks/ume/group/inner/",
                "games/roblox/fish-dive/",
                "ideas/broken/"
            ]
        );
        assert_eq!((files[2].name.as_str(), &files[2].owner), ("Fish Dive", &None));
        assert_eq!((files[2].tracks.len(), files[2].problems.len()), (1, 0));
        assert_eq!(files[3].problems.len(), 1);
        assert!(files[3].problems[0].contains("line 1"), "{}", files[3].problems[0]);
    }

    #[test]
    fn a_write_keeps_the_file_byte_for_byte() {
        let temp = Temp::new();
        temp.file("games/roblox/fish-dive/.workstation", SAMPLE);
        set_tags(&temp.0, "games/roblox/fish-dive/", vec!["roblox".into()]).unwrap();
        assert_eq!(fs::read_to_string(temp.0.join("games/roblox/fish-dive/.workstation")).unwrap(), SAMPLE);
    }

    #[test]
    fn add_writes_the_file_in_key_order_without_a_path() {
        let temp = Temp::new();
        temp.dir("tools/rename");
        add(&temp.0, entry("tools\\rename")).unwrap();
        let text = fs::read_to_string(temp.0.join("tools/rename/.workstation")).unwrap();
        assert_eq!(
            text,
            "{\n  \"name\": \"Rename\",\n  \"kind\": \"tool\",\n  \"stack\": [\"Rust\"],\n  \"owner\": \"local\",\n  \
             \"status\": \"prototyping\",\n  \"description\": \"Renames files.\",\n  \"tags\": [\"cli\"]\n}\n"
        );
        assert_eq!(read(&temp.0)[0].path, "tools/rename/");
    }

    #[test]
    fn add_refuses_bad_entries() {
        let temp = Temp::new();
        temp.dir("tools/rename");
        temp.file("tools/zeta/.workstation", SAMPLE);
        assert!(add(&temp.0, entry("tools/missing/")).is_err(), "no folder");
        assert!(add(&temp.0, entry("../outside/")).is_err(), "outside the workstation");
        assert!(add(&temp.0, entry("Tools/Zeta/")).is_err(), "already has one");
        assert!(add(&temp.0, Entry { kind: "thing".into(), ..entry("tools/rename/") }).is_err(), "unknown kind");
        assert!(add(&temp.0, Entry { description: " ".into(), ..entry("tools/rename/") }).is_err(), "no description");
        assert!(add(&temp.0, Entry { tags: vec!["Co Op".into()], ..entry("tools/rename/") }).is_err(), "bad tag");
        assert!(!temp.0.join("tools/rename/.workstation").exists(), "nothing was written");
        assert_eq!(fs::read_to_string(temp.0.join("tools/zeta/.workstation")).unwrap(), SAMPLE);
    }

    #[test]
    fn set_tags_needs_a_file() {
        let temp = Temp::new();
        temp.file("tools/zeta/.workstation", SAMPLE);
        // Backslashes and no trailing slash; the case matches, since Linux folders keep theirs.
        set_tags(&temp.0, "tools\\zeta", vec!["co-op".into(), "web".into()]).unwrap();
        assert_eq!(read(&temp.0)[0].tags, vec!["co-op", "web"]);
        assert!(set_tags(&temp.0, "tools/none/", vec![]).is_err());
        let old = r#"{ "name": "Old", "milestones": [] }"#;
        temp.file("tools/old/.workstation", old);
        assert!(set_tags(&temp.0, "tools/old/", vec![]).is_err(), "an incorrect file isn't changed");
        assert_eq!(fs::read_to_string(temp.0.join("tools/old/.workstation")).unwrap(), old);
    }
}
