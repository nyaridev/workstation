//! Filter: the pure logic behind the project list: the filters, grouping by kind, nesting a suite's repos under it, and
//! the values in use for the pickers.

// ── Imports ───────────────────────────────
use std::cmp::{Ordering, Reverse};
use std::collections::HashMap;

use serde_json::{Value, json};
use workstation_core::git::Status;
use workstation_core::scan::Project;

// ── Constants ─────────────────────────────
/// Group headings in display order.
const GROUPS: [(&[&str], &str); 10] = [
    (&["game"], "Games"),
    (&["mod"], "Mods"),
    (&["emulator"], "Emulators"),
    (&["app"], "Apps"),
    (&["tool"], "Tools"),
    (&["suite", "framework"], "Frameworks"),
    (&["asset-pack"], "Asset packs"),
    (&["research"], "Research"),
    (&["idea"], "Ideas"),
    (&["external"], "External"),
];
const OTHER: &str = "Other";
/// Archived projects always go to the last group.
const ARCHIVE: &str = "Archive";

/// The value of a picker (kind, status, owner, stack) that lets everything through.
pub const ANY: &str = "";

// ── Types ─────────────────────────────────
/// Git status by project or folder path; one without a status isn't a repo, or git couldn't read it.
pub type Statuses = HashMap<String, Status>;

/// Projects inside other projects (a suite's repos), by the parent's path.
pub type Inside = HashMap<String, Vec<Project>>;

/// How projects are ordered inside their group.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortBy {
    #[default]
    Name,
    Edited,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filters {
    pub query: String,
    /// A group's label ("Games", "Archive"…), or [`ANY`].
    pub group: String,
    /// A project must have every selected tag.
    pub tags: Vec<String>,
    pub status: String,
    /// A GitHub owner, "local", or [`ANY`].
    pub owner: String,
    /// One entry of a project's stack ("Roblox", "Electron"), or [`ANY`].
    pub stack: String,
    /// Only repos with uncommitted changes or unpushed commits.
    pub changed: bool,
    /// Only projects missing their `.workstation` ([`is_flagged`]).
    pub flagged: bool,
    /// Only projects with a milestone not done yet.
    pub planned: bool,
    /// Not a filter: the order inside each group.
    pub sort: SortBy,
}

/// One kind of project.
#[derive(Clone, Debug)]
pub struct Group<'a> {
    pub label: &'static str,
    pub projects: Vec<&'a Project>,
}

// ── Private helpers ───────────────────────
fn group_of(p: &Project) -> &'static str {
    if p.archived {
        return ARCHIVE;
    }
    GROUPS.iter().find(|(kinds, _)| kinds.contains(&p.kind.as_str())).map_or(OTHER, |(_, label)| label)
}

// Text split into runs of digits and what's between them, so "M2" comes before "M10".
fn chunks(text: &str) -> Vec<Result<u64, String>> {
    let mut chunks: Vec<(bool, String)> = Vec::new();
    for c in text.to_lowercase().chars() {
        let digit = c.is_ascii_digit();
        match chunks.last_mut() {
            Some((was, chunk)) if *was == digit => chunk.push(c),
            _ => chunks.push((digit, c.to_string())),
        }
    }
    chunks.into_iter().map(|(digit, c)| if digit { c.parse().map_err(|_| c) } else { Err(c) }).collect()
}

// ── Public API ────────────────────────────
/// Orders names as people do: whatever their case, numbers by value.
pub fn by_name(a: &str, b: &str) -> Ordering {
    let order = |a: &Result<u64, String>, b: &Result<u64, String>| match (a, b) {
        (Ok(a), Ok(b)) => a.cmp(b),
        (Ok(_), Err(_)) => Ordering::Less,
        (Err(_), Ok(_)) => Ordering::Greater,
        (Err(a), Err(b)) => a.cmp(b),
    };
    let (left, right) = (chunks(a), chunks(b));
    let first = left.iter().zip(&right).map(|(a, b)| order(a, b)).find(|o| o.is_ne());
    first.unwrap_or_else(|| left.len().cmp(&right.len())).then_with(|| a.cmp(b))
}

impl Filters {
    /// The filters to save for the next start: all but the search.
    pub fn save(&self) -> Value {
        json!({
            "group": self.group,
            "tags": self.tags,
            "status": self.status,
            "owner": self.owner,
            "stack": self.stack,
            "changed": self.changed,
            "flagged": self.flagged,
            "planned": self.planned,
            "sort": match self.sort {
                SortBy::Name => "name",
                SortBy::Edited => "edited",
            },
        })
    }

    /// Saved filters, from a file anyone could edit: unknown or ill-typed values take the defaults, and the search
    /// always starts empty.
    pub fn restore(saved: Option<&Value>) -> Filters {
        let saved = saved.unwrap_or(&Value::Null);
        let text = |key: &str| saved[key].as_str().unwrap_or(ANY).to_string();
        let flag = |key: &str| saved[key].as_bool().unwrap_or(false);
        let tags = saved["tags"].as_array().into_iter().flatten().filter_map(Value::as_str);
        Filters {
            query: String::new(),
            group: text("group"),
            tags: tags.map(String::from).collect(),
            status: text("status"),
            owner: text("owner"),
            stack: text("stack"),
            changed: flag("changed"),
            flagged: flag("flagged"),
            planned: flag("planned"),
            sort: if saved["sort"] == "edited" { SortBy::Edited } else { SortBy::Name },
        }
    }

    /// Nothing filtered, in the same order.
    pub fn cleared(&self) -> Filters {
        Filters { sort: self.sort, ..Filters::default() }
    }

    /// Whether `p` passes every filter. The search needs every word somewhere in the project.
    fn passes(&self, p: &Project, git: &Statuses, inside: &Inside) -> bool {
        let is = |wanted: &str, value: &str| wanted == ANY || wanted == value;
        if !is(&self.group, group_of(p))
            || !is(&self.status, &p.status)
            || !is(&self.owner, p.owner.as_deref().unwrap_or(ANY))
        {
            return false;
        }
        if self.stack != ANY && !p.stack.contains(&self.stack)
            || self.changed && !git_of(p, git, inside).is_some_and(|status| has_changes(&status))
            || self.flagged && !is_flagged(p)
            || self.planned && p.milestones.iter().all(|m| m.done)
            || !self.tags.iter().all(|tag| p.tags.contains(tag))
        {
            return false;
        }
        if self.query.trim().is_empty() {
            return true;
        }
        let fields = [&p.name, &p.path, &p.description].into_iter().chain(&p.notes).chain(&p.tags).chain(&p.stack);
        let text = fields.map(|field| field.to_lowercase()).collect::<Vec<_>>().join(" ");
        self.query.to_lowercase().split_whitespace().all(|word| text.contains(word))
    }

    /// Whether `p` shows: it passes every filter, or a project inside it does.
    pub fn show(&self, p: &Project, git: &Statuses, inside: &Inside) -> bool {
        self.passes(p, git, inside)
            || inside.get(&p.path).is_some_and(|c| c.iter().any(|c| self.passes(c, git, inside)))
    }
}

/// True when a repo has uncommitted changes or unpushed commits.
fn has_changes(git: &Status) -> bool {
    git.uncommitted > 0 || git.unpushed.unwrap_or(0) > 0
}

/// A project's git status; for one that isn't a repo itself (a suite, a game home), the sums over the repos inside it,
/// with no branch. `None` when there's nothing to show.
pub fn git_of(p: &Project, git: &Statuses, inside: &Inside) -> Option<Status> {
    if p.repo {
        return git.get(&p.path).cloned();
    }
    let children = inside.get(&p.path).into_iter().flatten().map(|c| &c.path);
    let repos: Vec<&Status> =
        children.chain(p.folders.iter().map(|f| &f.path)).filter_map(|path| git.get(path)).collect();
    if repos.is_empty() {
        return None;
    }
    Some(Status {
        branch: String::new(),
        uncommitted: repos.iter().map(|s| s.uncommitted).sum(),
        unpushed: Some(repos.iter().filter_map(|s| s.unpushed).sum()),
        behind: Some(repos.iter().filter_map(|s| s.behind).sum()),
        owner: None,
        repo: None,
    })
}

/// Whether a project needs attention: its folder has no `.workstation`. Archived folders are never flagged.
pub fn is_flagged(p: &Project) -> bool {
    !p.registered && !p.archived
}

/// Splits the list into top-level projects and, by parent path, the projects inside them (a suite's repos).
pub fn nest(projects: &[Project]) -> (Vec<Project>, Inside) {
    let parent_of = |p: &Project| {
        let around = projects.iter().filter(|other| other.path != p.path && p.path.starts_with(&other.path));
        around.max_by_key(|other| other.path.len())
    };
    let (mut top, mut inside) = (Vec::new(), Inside::new());
    for p in projects {
        match parent_of(p) {
            Some(parent) => inside.entry(parent.path.clone()).or_default().push(p.clone()),
            None => top.push(p.clone()),
        }
    }
    (top, inside)
}

/// Projects grouped by kind in a fixed order, then "Other" and "Archive"; empty groups are left out. Each group is by
/// name, or last edited first (`edited`: Unix seconds by path; those without a time go last, by name).
pub fn group<'a>(projects: &'a [Project], sort: SortBy, edited: &HashMap<String, u64>) -> Vec<Group<'a>> {
    let mut sorted: Vec<&Project> = projects.iter().collect();
    sorted.sort_by(|a, b| by_name(&a.name, &b.name));
    if sort == SortBy::Edited {
        sorted.sort_by_key(|p| Reverse(edited.get(&p.path)));
    }
    let labels = GROUPS.iter().map(|(_, label)| *label).chain([OTHER, ARCHIVE]);
    let groups = labels
        .map(|label| Group { label, projects: sorted.iter().copied().filter(|p| group_of(p) == label).collect() });
    groups.filter(|group| !group.projects.is_empty()).collect()
}

/// Every tag in use with how many projects have it, most used first, then by name.
pub fn tag_counts(projects: &[Project]) -> Vec<(String, usize)> {
    let mut counts: HashMap<&String, usize> = HashMap::new();
    for tag in projects.iter().flat_map(|p| &p.tags) {
        *counts.entry(tag).or_default() += 1;
    }
    let mut counts: Vec<_> = counts.into_iter().map(|(tag, n)| (tag.clone(), n)).collect();
    counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| by_name(&a.0, &b.0)));
    counts
}

/// The distinct non-empty values among `values`, sorted.
pub fn values_in_use<'a>(values: impl Iterator<Item = &'a String>) -> Vec<String> {
    let mut values: Vec<String> = values.filter(|value| !value.is_empty()).cloned().collect();
    values.sort_by(|a, b| by_name(a, b));
    values.dedup();
    values
}

#[cfg(test)]
#[path = "filter_tests.rs"]
mod tests;
