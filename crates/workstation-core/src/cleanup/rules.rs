//! Rules: the list of what can be removed. A name alone isn't enough (`target` and `build` are also what people call their
//! own folders), so most rules need a file beside it that says which tool made it. The user turns rules on and off and adds
//! names of their own.

// ── Imports ───────────────────────────────
use std::collections::HashMap;

use crate::settings::Cleanup;

// ── Types ─────────────────────────────────
/// How a rule knows what's its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// By its name, beside one of the rule's files if it lists any.
    Named,
    /// The same, and only what git ignores: outside a repo nothing says it was built.
    Ignored,
    /// The same, and any folder Cargo built into: a workspace can share one of another name.
    Cargo,
    /// By the tag tools put in a cache (bford.info/cachedir).
    Tagged,
    /// A second checkout made with `git worktree`.
    Worktree,
}

/// One line of the list.
#[derive(Clone, Debug)]
pub struct Rule {
    /// What its switch is saved under.
    pub id: String,
    pub title: String,
    /// What it is, and how it comes back.
    pub about: String,
    /// Names of files and folders; `*` stands for any text.
    pub names: Vec<String>,
    /// It counts only next to one of these; anywhere when there are none.
    pub beside: Vec<String>,
    pub(super) kind: Kind,
    pub on: bool,
    /// The user added it.
    pub own: bool,
}

/// The names of the rules that are on, ready to be looked up: every file of a workstation is.
pub(super) struct Names<'a> {
    rules: &'a [Rule],
    whole: HashMap<&'a str, Vec<usize>>,
    /// The ones with a `*`.
    patterns: Vec<(&'a str, usize)>,
}

/// A rule that comes with the app: its id, title, what it is, names, files beside it, kind and whether it starts on.
type Known = (&'static str, &'static str, &'static str, &'static [&'static str], &'static [&'static str], Kind, bool);

// ── Constants ─────────────────────────────
const KNOWN: [Known; 16] = [
    (
        "worktrees",
        "Git worktrees",
        "Extra checkouts of a repo, often left by agents. Their branches stay in the repo.",
        &[],
        &[],
        Kind::Worktree,
        true,
    ),
    ("dump", "_dump folders", "What a project no longer uses, set aside.", &["_dump"], &[], Kind::Named, true),
    ("rust", "Rust builds", "Cargo builds them again.", &["target"], &["Cargo.toml"], Kind::Cargo, true),
    (
        "node",
        "Node packages",
        "Your package manager installs them again.",
        &["node_modules"],
        &["package.json"],
        Kind::Named,
        true,
    ),
    (
        "python-env",
        "Python environments",
        "You install them again from the project's requirements.",
        &[".venv", "venv"],
        &["pyproject.toml", "requirements*.txt", "setup.py", "Pipfile"],
        Kind::Named,
        true,
    ),
    (
        "python",
        "Python caches",
        "Python and its tools write them again.",
        &["__pycache__", ".pytest_cache", ".mypy_cache", ".ruff_cache"],
        &[],
        Kind::Named,
        true,
    ),
    (
        "web",
        "Web caches and test reports",
        "The project's tools write them again.",
        &[
            ".next",
            ".nuxt",
            ".output",
            ".svelte-kit",
            ".astro",
            ".angular",
            ".turbo",
            ".vite",
            ".wxt",
            ".parcel-cache",
            ".nyc_output",
            "coverage",
            "test-results",
            "playwright-report",
            "*.tsbuildinfo",
        ],
        &["package.json"],
        Kind::Named,
        true,
    ),
    (
        "godot",
        "Godot import caches",
        "Godot imports the files again when the project opens.",
        &[".godot"],
        &["project.godot"],
        Kind::Named,
        true,
    ),
    (
        "unity",
        "Unity caches",
        "Unity imports the files again when the project opens.",
        &["Library", "Temp", "Obj"],
        &["ProjectSettings"],
        Kind::Named,
        true,
    ),
    (
        "unreal",
        "Unreal caches",
        "Unreal builds them again when the project opens.",
        &["Intermediate", "DerivedDataCache"],
        &["*.uproject"],
        Kind::Named,
        true,
    ),
    (
        "dotnet",
        ".NET and Visual Studio files",
        "Visual Studio and dotnet write them again.",
        &["obj", ".vs"],
        &["*.csproj", "*.vcxproj", "*.sln", "*.slnx"],
        Kind::Named,
        true,
    ),
    (
        "gradle",
        "Gradle caches",
        "Gradle writes them again.",
        &[".gradle"],
        &["build.gradle*", "settings.gradle*"],
        Kind::Named,
        true,
    ),
    (
        "caches",
        "Marked caches",
        "Folders their own tool marks as a cache. Large downloads, like AI models, take a while to get back.",
        &[],
        &[],
        Kind::Tagged,
        true,
    ),
    (
        "system",
        "System leftovers",
        "Windows and macOS write them again.",
        &["Thumbs.db", ".DS_Store"],
        &[],
        Kind::Named,
        true,
    ),
    (
        "built",
        "Built programs",
        "What a project builds, where Git ignores it. Starts off: you may be using one.",
        &["dist", "build", "out", "bin"],
        &["package.json", "pyproject.toml", "*.csproj", "CMakeLists.txt", "build.gradle*"],
        Kind::Ignored,
        false,
    ),
    ("logs", "Log files", "Starts off: the last ones can explain a problem.", &["*.log"], &[], Kind::Named, false),
];

/// What no rule may name: a repo's history and a project's own record.
const NEVER: [&str; 2] = [".git", ".workstation"];

// ── Private helpers ───────────────────────
/// Whether `name` is what `pattern` describes, letter by letter: `Target` can be someone's own folder.
pub(super) fn fits(pattern: &str, name: &str) -> bool {
    let Some((start, rest)) = pattern.split_once('*') else { return pattern == name };
    let Some(mut left) = name.strip_prefix(start) else { return false };
    let mut parts: Vec<&str> = rest.split('*').collect();
    let end = parts.pop().unwrap_or_default();
    for part in parts {
        let Some(at) = left.find(part) else { return false };
        left = &left[at + part.len()..];
    }
    left.ends_with(end)
}

// ── Public API ────────────────────────────
impl<'a> Names<'a> {
    pub(super) fn new(rules: &'a [Rule]) -> Names<'a> {
        let mut names = Names { rules, whole: HashMap::new(), patterns: Vec::new() };
        for (i, rule) in rules.iter().enumerate().filter(|(_, rule)| rule.on) {
            for name in &rule.names {
                if name.contains('*') {
                    names.patterns.push((name, i));
                } else {
                    names.whole.entry(name).or_default().push(i);
                }
            }
        }
        names
    }

    /// The first rule about something called `name`, by its place in the list; `beside` gives the names around it.
    pub(super) fn rule<'b, I: Iterator<Item = &'b str>>(&self, name: &str, beside: impl Fn() -> I) -> Option<usize> {
        let near = |i: &usize| {
            let wanted = &self.rules[*i].beside;
            wanted.is_empty() || beside().any(|other| wanted.iter().any(|pattern| fits(pattern, other)))
        };
        let whole = self.whole.get(name).into_iter().flatten().copied();
        let patterns = self.patterns.iter().filter(|(pattern, _)| fits(pattern, name)).map(|(_, i)| *i);
        whole.chain(patterns).filter(near).min()
    }
}

/// The whole list: the user's own rules, then the app's, each on or off as saved.
pub fn rules(saved: &Cleanup) -> Vec<Rule> {
    let own = saved.own.iter().map(|own| Rule {
        id: own.id(),
        title: own.name.clone(),
        about: if own.beside.is_empty() { "Anywhere.".into() } else { format!("Only next to {}.", own.beside) },
        names: vec![own.name.clone()],
        beside: Some(own.beside.clone()).filter(|beside| !beside.is_empty()).into_iter().collect(),
        kind: Kind::Named,
        on: true,
        own: true,
    });
    let text = |list: &[&str]| list.iter().map(|text| text.to_string()).collect();
    let known = KNOWN.iter().map(|(id, title, about, names, beside, kind, on)| Rule {
        id: id.to_string(),
        title: title.to_string(),
        about: about.to_string(),
        names: text(names),
        beside: text(beside),
        kind: *kind,
        on: saved.switched.get(*id).copied().unwrap_or(*on),
        own: false,
    });
    own.chain(known).collect()
}

/// What was typed as a name, or why it can't be one.
pub fn checked_name(typed: &str) -> Result<String, String> {
    let name = typed.trim();
    if name.is_empty() {
        return Err("Type a file or folder name.".into());
    }
    if name.contains(['/', '\\']) {
        return Err("Type a name, not a path.".into());
    }
    if name.chars().all(|c| "*.? ".contains(c)) {
        return Err("That would match everything.".into());
    }
    if NEVER.iter().any(|never| fits(name, never)) {
        return Err(format!("{name} would match a project's Git history or its .workstation file."));
    }
    Ok(name.into())
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::settings::Own;

    #[test]
    fn a_star_stands_for_any_text_and_case_counts() {
        for (pattern, name) in
            [("target", "target"), ("*.log", "a.log"), ("req*.txt", "req-dev.txt"), ("a*b*c", "a1bb2c")]
        {
            assert!(fits(pattern, name), "{pattern} {name}");
        }
        for (pattern, name) in [("target", "Target"), ("*.log", "log"), ("req*.txt", "req.md"), ("a*b*c", "acb")] {
            assert!(!fits(pattern, name), "{pattern} {name}");
        }
    }

    #[test]
    fn saved_switches_win_and_own_rules_come_first() {
        let all = rules(&Cleanup::default());
        assert_eq!(all.iter().map(|r| &r.id).collect::<HashSet<_>>().len(), KNOWN.len(), "each has its own id");
        let on = |rules: &[Rule], id: &str| rules.iter().find(|r| r.id == id).unwrap().on;
        assert!(on(&all, "rust") && !on(&all, "built"));
        let own = Own { name: "tmp".into(), beside: "game.json".into() };
        let switched = [("rust".to_string(), false), ("built".to_string(), true)].into();
        let all = rules(&Cleanup { own: vec![own], switched });
        assert!(!on(&all, "rust") && on(&all, "built"));
        let names = Names::new(&all);
        assert!(all[0].own);
        assert_eq!(names.rule("tmp", || ["game.json"].into_iter()), Some(0));
        assert_eq!(names.rule("tmp", || [].into_iter()), None);
        assert_eq!(names.rule("target", || ["Cargo.toml"].into_iter()), None, "its rule is off");
    }

    #[test]
    fn a_name_that_would_take_too_much_is_refused() {
        assert_eq!(checked_name("  *.bak "), Ok("*.bak".into()));
        for typed in ["", "*", "*.*", "a/b", "a\\b", ".git", ".g*", ".workstation", "*station"] {
            assert!(checked_name(typed).is_err(), "{typed}");
        }
    }
}
