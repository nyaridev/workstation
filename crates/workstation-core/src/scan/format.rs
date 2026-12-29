//! Format: what a `.workstation` file must look like (`docs/workstation-file.md`). There is one structure: anything else,
//! an unknown key too, is a problem, each named with its place. `scan-projects.ps1` says the same about the same files;
//! `format_samples.json` tests both.

// ── Imports ───────────────────────────────
use serde_json::{Map, Value};

use super::registry::{KINDS, STATUSES, is_tag};

// ── Types ─────────────────────────────────
type Object = Map<String, Value>;

/// An object being checked, and what's wrong in the file so far.
struct Check<'a> {
    object: &'a Object,
    /// Where it is, in front of each problem: `Server, M2 World: `. Empty for the file itself.
    at: String,
    problems: &'a mut Vec<String>,
}

// ── Private helpers ───────────────────────
fn text(value: &Value) -> Option<&str> {
    value.as_str().filter(|text| !text.trim().is_empty())
}

/// GitHub's own rule for names, near enough: letters, digits and dashes, no dash first.
fn is_owner(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('-') && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

impl Check<'_> {
    fn say(&mut self, problem: impl std::fmt::Display) {
        self.problems.push(format!("{}{problem}", self.at));
    }

    /// The value at `key`; a missing one is a problem when it's required.
    fn get(&mut self, key: &str, required: bool) -> Option<Value> {
        let value = self.object.get(key).cloned();
        if value.is_none() && required {
            self.say(format_args!("\"{key}\" is missing"));
        }
        value
    }

    fn text(&mut self, key: &str, required: bool) -> Option<String> {
        let value = self.get(key, required)?;
        let found = text(&value).map(String::from);
        if found.is_none() {
            self.say(format_args!("\"{key}\" must be text, and not empty"));
        }
        found
    }

    fn one_of(&mut self, key: &str, allowed: &[&str]) {
        if let Some(value) = self.text(key, true)
            && !allowed.contains(&value.as_str())
        {
            self.say(format_args!("\"{key}\" can't be \"{value}\""));
        }
    }

    fn texts(&mut self, key: &str) -> Vec<String> {
        let Some(value) = self.get(key, true) else { return Vec::new() };
        let all = value.as_array().and_then(|list| list.iter().map(|v| text(v).map(String::from)).collect());
        all.unwrap_or_else(|| {
            self.say(format_args!("\"{key}\" must be a list of texts"));
            Vec::new()
        })
    }

    fn done(&mut self) {
        if self.get("done", true).is_some_and(|done| !done.is_boolean()) {
            self.say("\"done\" must be true or false");
        }
    }

    /// Checks each object in the list at `key` with `each`. They're called `what`, and by their names, no two the same.
    fn list(&mut self, key: &str, what: &str, required: bool, each: fn(&mut Check)) {
        let Some(value) = self.get(key, required) else { return };
        let Some(list) = value.as_array().filter(|list| !list.is_empty()) else {
            return self.say(format_args!("\"{key}\" must be a list with at least one {what}"));
        };
        let mut names = Vec::new();
        for (i, item) in list.iter().enumerate() {
            let name = item.get("name").and_then(text);
            let called = name.map_or(format!("{what} {}", i + 1), String::from);
            let Some(object) = item.as_object() else {
                self.say(format_args!("{called} must be an object"));
                continue;
            };
            if let Some(name) = name {
                if names.contains(&name) {
                    self.say(format_args!("two {what}s are named \"{name}\""));
                }
                names.push(name);
            }
            let around = self.at.strip_suffix(": ").map_or(String::new(), |at| format!("{at}, "));
            each(&mut Check { object, at: format!("{around}{called}: "), problems: self.problems });
        }
    }

    /// Everything that isn't one of `known`.
    fn nothing_but(&mut self, known: &[&str]) {
        for key in self.object.keys().filter(|key| !known.contains(&key.as_str())) {
            self.say(format_args!("\"{key}\" isn't a known field"));
        }
    }
}

fn track(check: &mut Check) {
    check.text("name", true);
    check.text("description", true);
    check.list("milestones", "milestone", true, milestone);
    check.nothing_but(&["name", "description", "milestones"]);
}

fn milestone(check: &mut Check) {
    check.text("name", true);
    check.text("description", false);
    match (check.object.contains_key("done"), check.object.contains_key("steps")) {
        (true, true) => check.say("has both \"done\" and \"steps\""),
        (false, false) => check.say("needs \"done\" or \"steps\""),
        (true, false) => check.done(),
        (false, true) => check.list("steps", "step", true, step),
    }
    check.nothing_but(&["name", "description", "done", "steps"]);
}

fn step(check: &mut Check) {
    check.text("name", true);
    check.text("description", false);
    check.done();
    check.nothing_but(&["name", "description", "done"]);
}

// ── Public API ────────────────────────────
/// Everything wrong with a project's file; nothing when it's right.
pub fn problems(file: &Value) -> Vec<String> {
    let mut problems = Vec::new();
    let Some(object) = file.as_object() else { return vec!["the file must be a JSON object".into()] };
    let check = &mut Check { object, at: String::new(), problems: &mut problems };
    check.text("name", true);
    check.one_of("kind", &KINDS);
    check.texts("stack");
    let owner = check.get("owner", true);
    if owner.is_some_and(|owner| !owner.is_null() && !owner.as_str().is_some_and(is_owner)) {
        check.say("\"owner\" must be a GitHub name, \"local\" or null");
    }
    check.one_of("status", &STATUSES);
    check.text("description", true);
    for tag in check.texts("tags").iter().filter(|tag| !is_tag(tag)) {
        check.say(format_args!("the tag \"{tag}\" may only have lowercase letters, digits and dashes"));
    }
    check.text("notes", false);
    check.list("tracks", "track", false, track);
    check.nothing_but(&["name", "kind", "stack", "owner", "status", "description", "tags", "notes", "tracks"]);
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sample_has_its_problems_and_no_others() {
        let samples: Value = serde_json::from_str(include_str!("format_samples.json")).unwrap();
        for sample in samples["samples"].as_array().unwrap() {
            let mut file = samples["file"].clone();
            for (key, value) in sample["with"].as_object().unwrap() {
                file[key] = value.clone();
            }
            for key in sample["without"].as_array().into_iter().flatten() {
                file.as_object_mut().unwrap().shift_remove(key.as_str().unwrap());
            }
            assert_eq!(Value::from(problems(&file)), sample["problems"], "{sample}");
        }
        assert_eq!(problems(&Value::from("text")), ["the file must be a JSON object"]);
    }
}
