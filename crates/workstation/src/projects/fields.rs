//! Fields: how a `.workstation` file's fields show and start, and turning typed text into a tag.

/// A status's color token, or `None` for on-hold and unknown ones (a hand-edited `.workstation`): a neutral badge.
pub fn status_color(status: &str) -> Option<&'static str> {
    Some(match status {
        "concept" => "--iro-pink",
        "planning" => "--iro-purple",
        "researching" => "--iro-cyan",
        "prototyping" => "--iro-orange",
        "in-development" => "--iro-blue",
        "released" => "--iro-green",
        "maintained" => "--iro-yellow",
        "complete" => "--iro-accent",
        _ => return None,
    })
}

/// The status a newly registered project starts with: ideas are concepts, research is researching.
pub fn starting_status(kind: &str) -> &'static str {
    match kind {
        "idea" => "concept",
        "research" => "researching",
        _ => "prototyping",
    }
}

/// Lowercase kebab-case, the shape every tag has: "Co Op!" → "co-op". Empty when nothing usable is left.
pub fn to_tag(text: &str) -> String {
    let lower = text.to_lowercase();
    let words = lower.split(|c: char| !c.is_ascii_lowercase() && !c.is_ascii_digit()).filter(|word| !word.is_empty());
    words.collect::<Vec<_>>().join("-")
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use workstation_core::scan::STATUSES;

    use super::*;

    #[test]
    fn each_status_but_on_hold_has_its_own_color() {
        let colors: Vec<_> = STATUSES.iter().filter(|s| **s != "on-hold").map(|s| status_color(s)).collect();
        assert!(!colors.contains(&None));
        assert_eq!(colors.iter().collect::<HashSet<_>>().len(), colors.len());
        assert_eq!(status_color("on-hold"), None);
        assert_eq!(status_color("shipped"), None);
    }

    #[test]
    fn a_new_project_starts_with_its_kinds_status() {
        assert_eq!(starting_status("idea"), "concept");
        assert_eq!(starting_status("research"), "researching");
        assert_eq!(starting_status("game"), "prototyping");
    }

    #[test]
    fn typed_text_becomes_a_tag() {
        assert_eq!(to_tag("Co Op!"), "co-op");
        assert_eq!(to_tag("  Game_Design  "), "game-design");
        assert_eq!(to_tag("roblox"), "roblox");
        assert_eq!(to_tag(" -- "), "");
        assert_eq!(to_tag("Świat"), "wiat");
    }
}
