//! Diff: a file's hunks split into lines with their old and new line numbers, as an editor's diff view shows them, and
//! the words for git's status letters.

// ── Types ─────────────────────────────────
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Hunk,
    Add,
    Del,
    Same,
    /// git's "\ No newline" and the "… more lines" cut.
    Note,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row<'a> {
    pub kind: Kind,
    /// The line's number before and after the change; `None` where the line isn't on that side.
    pub old: Option<usize>,
    pub new: Option<usize>,
    /// The line without its +, - or space.
    pub text: &'a str,
}

// ── Private helpers ───────────────────────
/// Where a `@@ -a,b +c,d @@` line's hunk starts, before and after.
fn hunk(line: &str) -> Option<(usize, usize)> {
    let (sides, _) = line.strip_prefix("@@ -")?.split_once(" @@")?;
    let (old, new) = sides.split_once(" +")?;
    let start = |side: &str| side.split(',').next()?.parse().ok();
    Some((start(old)?, start(new)?))
}

// ── Public API ────────────────────────────
/// Splits a file's hunks into numbered rows.
pub fn rows(diff: &str) -> Vec<Row<'_>> {
    let (mut old, mut new) = (0, 0);
    let next = |number: &mut usize| {
        *number += 1;
        Some(*number - 1)
    };
    let row = |line| {
        if let Some(starts) = hunk(line) {
            (old, new) = starts;
            return Row { kind: Kind::Hunk, old: None, new: None, text: line };
        }
        let text = line.get(1..).unwrap_or_default();
        match line.as_bytes().first() {
            Some(b'+') => Row { kind: Kind::Add, old: None, new: next(&mut new), text },
            Some(b'-') => Row { kind: Kind::Del, old: next(&mut old), new: None, text },
            Some(b' ') => Row { kind: Kind::Same, old: next(&mut old), new: next(&mut new), text },
            _ => Row { kind: Kind::Note, old: None, new: None, text: line },
        }
    };
    diff.split('\n').map(row).collect()
}

/// A word for git's two status letters (` M`, `A `, `??`); the staged letter wins when both are set.
pub fn change_label(code: &str) -> String {
    if code == "??" {
        return "untracked".into();
    }
    if code.contains('U') || code == "AA" || code == "DD" {
        return "conflict".into();
    }
    let word = match code.trim_start().chars().next() {
        Some('M') => "modified",
        Some('A') => "added",
        Some('D') => "deleted",
        Some('R') => "renamed",
        Some('C') => "copied",
        Some('T') => "type changed",
        _ => code.trim(),
    };
    word.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_each_side_from_the_hunk_header_and_keeps_notes_apart() {
        let diff =
            "@@ -10,3 +10,3 @@ fn main()\n keep\n-old\n+new\n\\ No newline at end of file\n@@ -40 +40,2 @@\n+a\n";
        let found: Vec<_> = rows(diff).into_iter().map(|r| (r.kind, r.old, r.new, r.text)).collect();
        let expected = [
            (Kind::Hunk, None, None, "@@ -10,3 +10,3 @@ fn main()"),
            (Kind::Same, Some(10), Some(10), "keep"),
            (Kind::Del, Some(11), None, "old"),
            (Kind::Add, None, Some(11), "new"),
            (Kind::Note, None, None, "\\ No newline at end of file"),
            (Kind::Hunk, None, None, "@@ -40 +40,2 @@"),
            (Kind::Add, None, Some(40), "a"),
            (Kind::Note, None, None, ""),
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn names_gits_status_letters() {
        let words = [" M", "A ", "MM", "??", "UU", " D", "R ", "X "].map(change_label);
        assert_eq!(words, ["modified", "added", "modified", "untracked", "conflict", "deleted", "renamed", "X"]);
    }
}
