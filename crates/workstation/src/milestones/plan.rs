//! Plan: where a project stands in its plans, for its row and the milestones panel. A project has one plan, or several
//! tracks of milestones ("Server", "Rewrite") named by each milestone's `track`. A milestone can be split into steps; the
//! counts are of the smallest pieces, so finishing a step moves the bar.

use workstation_core::scan::Milestone;

// ── Types ─────────────────────────────────
/// A plan's progress: the milestone being worked on (the first not done), and how many of its pieces are done.
#[derive(Clone, Debug, PartialEq)]
pub struct Progress<'a> {
    pub current: &'a Milestone,
    /// Of `current`, from 0.
    pub index: usize,
    pub done: usize,
    pub total: usize,
}

/// One plan of a project: its milestones in order and where it stands.
#[derive(Clone, Debug, PartialEq)]
pub struct Track<'a> {
    /// `None` for a project's single, unnamed plan.
    pub name: Option<&'a str>,
    pub milestones: Vec<&'a Milestone>,
    /// `None` once every milestone is done.
    pub progress: Option<Progress<'a>>,
}

// ── Public API ────────────────────────────
impl Progress<'_> {
    /// What's being worked on; a step's name carries its milestone's number ("M2b").
    pub fn name(&self) -> &str {
        self.current.steps.iter().find(|step| !step.done).map_or(&self.current.name, |step| &step.name)
    }
}

/// How many pieces of a plan are done, and how many it has: a milestone's steps, or the milestone itself when it has
/// none.
pub fn count_of(milestones: &[&Milestone]) -> (usize, usize) {
    milestones.iter().fold((0, 0), |(done, total), m| match m.steps.len() {
        0 => (done + usize::from(m.done), total + 1),
        steps => (done + m.steps.iter().filter(|step| step.done).count(), total + steps),
    })
}

/// Where a plan stands, or `None` when there's no plan or every milestone is done.
fn progress_of<'a>(milestones: &[&'a Milestone]) -> Option<Progress<'a>> {
    let index = milestones.iter().position(|m| !m.done)?;
    let (done, total) = count_of(milestones);
    Some(Progress { current: milestones[index], index, done, total })
}

/// The project's milestones split by track, in the order each track first shows up.
pub fn tracks_of(milestones: &[Milestone]) -> Vec<Track<'_>> {
    let mut tracks: Vec<Track> = Vec::new();
    for m in milestones {
        let name = m.track.as_deref();
        match tracks.iter_mut().find(|track| track.name == name) {
            Some(track) => track.milestones.push(m),
            None => tracks.push(Track { name, milestones: vec![m], progress: None }),
        }
    }
    for track in &mut tracks {
        track.progress = progress_of(&track.milestones);
    }
    tracks
}

#[cfg(test)]
mod tests {
    use workstation_core::scan::Step;

    use super::*;

    fn m(name: &str, done: bool, track: Option<&str>) -> Milestone {
        Milestone { name: name.into(), done, description: None, track: track.map(String::from), steps: Vec::new() }
    }

    fn step(name: &str, done: bool) -> Step {
        Step { name: name.into(), done, description: None }
    }

    // The single plan's name, index, done and total.
    fn progress(milestones: &[Milestone]) -> Option<(String, usize, usize, usize)> {
        let progress = tracks_of(milestones).into_iter().next()?.progress?;
        Some((progress.name().to_string(), progress.index, progress.done, progress.total))
    }

    #[test]
    fn works_on_the_first_milestone_not_done() {
        let plan = [m("M1", true, None), m("M2", true, None), m("M3", false, None), m("M4", false, None)];
        assert_eq!(progress(&plan), Some(("M3".into(), 2, 2, 4)));
        assert_eq!(progress(&[m("M1", false, None), m("M2", true, None)]), Some(("M1".into(), 0, 1, 2)));
    }

    #[test]
    fn a_split_milestone_counts_its_steps() {
        let split = Milestone {
            steps: vec![step("M2a", true), step("M2b", false), step("M2c", false)],
            ..m("M2", false, None)
        };
        let plan = [m("M1", true, None), split, m("M3", false, None)];
        assert_eq!(progress(&plan), Some(("M2b".into(), 1, 2, 5)));
    }

    #[test]
    fn a_missing_or_finished_plan_has_no_progress() {
        assert_eq!(progress(&[]), None);
        assert_eq!(progress(&[m("M1", true, None), m("M2", true, None)]), None);
    }

    #[test]
    fn tracks_come_in_the_order_they_first_show_up() {
        let (server, rewrite) = (Some("Server"), Some("Rewrite"));
        let plan = [m("S1", true, server), m("R1", true, rewrite), m("S2", false, server), m("R2", true, rewrite)];
        let tracks = tracks_of(&plan);
        let names = |t: &Track| t.milestones.iter().map(|m| m.name.clone()).collect::<Vec<_>>();
        assert_eq!((tracks[0].name, names(&tracks[0])), (server, vec!["S1".to_string(), "S2".to_string()]));
        assert_eq!((tracks[1].name, names(&tracks[1])), (rewrite, vec!["R1".to_string(), "R2".to_string()]));
        assert_eq!(tracks[0].progress.as_ref().map(Progress::name), Some("S2"));
        assert_eq!(tracks[1].progress, None);
        assert_eq!(tracks_of(&plan[..0]), []);
        assert_eq!(tracks_of(&[m("M1", false, None)])[0].name, None);
    }
}
