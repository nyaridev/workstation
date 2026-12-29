//! Plan: where a project stands in its tracks, for its row and the milestones panel. A milestone can be split into steps;
//! the counts are of the smallest pieces, so finishing a step moves the bar.

use workstation_core::scan::{Milestone, Track};

// ── Types ─────────────────────────────────
/// A track's progress: the milestone being worked on (the first not done), and how many of its pieces are done.
#[derive(Clone, Debug, PartialEq)]
pub struct Progress<'a> {
    pub current: &'a Milestone,
    /// Of `current`, from 0.
    pub index: usize,
    pub done: usize,
    pub total: usize,
}

// ── Public API ────────────────────────────
impl Progress<'_> {
    /// What's being worked on; a step's name carries its milestone's number ("M2b").
    pub fn name(&self) -> &str {
        self.current.steps.iter().find(|step| !step.done).map_or(&self.current.name, |step| &step.name)
    }
}

/// How many pieces of some milestones are done, and how many they have: a milestone's steps, or the milestone itself when
/// it has none.
pub fn count_of(milestones: &[Milestone]) -> (usize, usize) {
    milestones.iter().fold((0, 0), |(done, total), m| match m.steps.len() {
        0 => (done + usize::from(m.done), total + 1),
        steps => (done + m.steps.iter().filter(|step| step.done).count(), total + steps),
    })
}

/// Where a track stands, or `None` once every milestone is done.
pub fn progress_of(track: &Track) -> Option<Progress<'_>> {
    let index = track.milestones.iter().position(|m| !m.done)?;
    let (done, total) = count_of(&track.milestones);
    Some(Progress { current: &track.milestones[index], index, done, total })
}

/// Whether something in the tracks is left to do.
pub fn is_left(tracks: &[Track]) -> bool {
    tracks.iter().any(|track| progress_of(track).is_some())
}

#[cfg(test)]
mod tests {
    use workstation_core::scan::Step;

    use super::*;

    fn m(name: &str, done: bool) -> Milestone {
        Milestone { name: name.into(), done, description: None, steps: Vec::new() }
    }

    fn step(name: &str, done: bool) -> Step {
        Step { name: name.into(), done, description: None }
    }

    // What a track works on, its index, and how many are done of how many.
    fn progress(milestones: &[Milestone]) -> Option<(String, usize, usize, usize)> {
        let track = Track { name: "App".into(), description: "All of it.".into(), milestones: milestones.to_vec() };
        progress_of(&track).map(|p| (p.name().to_string(), p.index, p.done, p.total))
    }

    #[test]
    fn works_on_the_first_milestone_not_done() {
        let plan = [m("M1", true), m("M2", true), m("M3", false), m("M4", false)];
        assert_eq!(progress(&plan), Some(("M3".into(), 2, 2, 4)));
        assert_eq!(progress(&[m("M1", false), m("M2", true)]), Some(("M1".into(), 0, 1, 2)));
        assert_eq!(progress(&[m("M1", true), m("M2", true)]), None);
    }

    #[test]
    fn a_split_milestone_counts_its_steps() {
        let steps = vec![step("M2a", true), step("M2b", false), step("M2c", false)];
        let plan = [m("M1", true), Milestone { steps, ..m("M2", false) }, m("M3", false)];
        assert_eq!(progress(&plan), Some(("M2b".into(), 1, 2, 5)));
    }
}
