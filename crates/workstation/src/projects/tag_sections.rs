//! Tag sections: the tag dialog's list in an order that's quick to scan: the tags used most, then the rest from A to Z, or
//! only the ones that match what was typed.

use super::filter::by_name;

/// A tag and how many projects have it.
pub type TagCount = (String, usize);

/// How many lead as "Most used": three rows of the dialog's three columns.
const MOST_USED: usize = 9;

/// The sections with something in them; `tags` comes most used first, `typed` as a tag or empty.
pub fn tag_sections(tags: &[TagCount], typed: &str) -> Vec<(&'static str, Vec<TagCount>)> {
    let sections = if typed.is_empty() {
        let (most, rest) = tags.split_at(tags.len().min(MOST_USED));
        let mut rest = rest.to_vec();
        rest.sort_by(|a, b| by_name(&a.0, &b.0));
        vec![("Most used", most.to_vec()), ("Everything else", rest)]
    } else {
        vec![("Matches", tags.iter().filter(|(tag, _)| tag.contains(typed)).cloned().collect())]
    };
    sections.into_iter().filter(|(_, tags)| !tags.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Nine used often, then three used once, as they come: most used first.
    fn names(typed: &str) -> Vec<(&'static str, String)> {
        let often = ["roblox", "ume", "godot", "rust", "web", "ui", "rng", "steam", "forge"];
        let mut tags: Vec<TagCount> = often.iter().enumerate().map(|(i, tag)| (tag.to_string(), 20 - i)).collect();
        tags.extend(["wiki", "2d", "pixel-art"].map(|tag| (tag.to_string(), 1)));
        let words = |tags: Vec<TagCount>| tags.into_iter().map(|(tag, _)| tag).collect::<Vec<_>>().join(" ");
        tag_sections(&tags, typed).into_iter().map(|(title, tags)| (title, words(tags))).collect()
    }

    #[test]
    fn the_most_used_lead_then_the_rest_from_a_to_z() {
        let most = "roblox ume godot rust web ui rng steam forge".to_string();
        assert_eq!(names(""), [("Most used", most), ("Everything else", "2d pixel-art wiki".into())]);
    }

    #[test]
    fn typing_shows_only_what_matches_and_no_empty_section() {
        assert_eq!(names("ui"), [("Matches", "ui".to_string())]);
        assert_eq!(names("w"), [("Matches", "web wiki".to_string())]);
        assert_eq!(names("nothing-like-it"), []);
        assert_eq!(tag_sections(&[], ""), []);
    }
}
