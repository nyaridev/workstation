//! Update: what the app's own updater knows. The notice under the header and Settings → About show it.

// ── Types ─────────────────────────────────
/// What the updater is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Checking,
    /// How much of the update has downloaded, 0 to 1, once that's known.
    Downloading(Option<f32>),
    Installing,
}

/// The running version and what GitHub has.
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub current: String,
    /// A newer version, once a check found one.
    pub latest: Option<String>,
    pub step: Option<Step>,
    /// Why the last check or install failed.
    pub error: Option<String>,
    /// An installed build; a development run never checks.
    pub can_update: bool,
    /// This system can't replace the app itself, so installing opens the download page.
    pub by_hand: bool,
    /// When the last check finished, in Unix seconds.
    pub checked_at: Option<u64>,
    /// The version the user put off with "Later", until the next start.
    pub put_off: Option<String>,
}

impl Default for State {
    fn default() -> State {
        State {
            current: env!("CARGO_PKG_VERSION").into(),
            latest: None,
            step: None,
            error: None,
            can_update: false,
            by_hand: false,
            checked_at: None,
            put_off: None,
        }
    }
}

impl State {
    /// The newer version the notice shows, if it shows.
    pub fn offered(&self) -> Option<&str> {
        self.latest.as_deref().filter(|latest| self.can_update && self.put_off.as_deref() != Some(latest))
    }

    /// The notice's words for where the update is.
    pub fn line(&self, latest: &str) -> String {
        match self.step {
            Some(Step::Downloading(Some(done))) => {
                format!("Downloading Workstation {latest} {}%", (done * 100.0).round())
            }
            Some(Step::Downloading(None)) => format!("Downloading Workstation {latest}"),
            Some(Step::Installing) => "Installing; Workstation restarts".into(),
            _ => format!("Workstation {latest} is out. You have {}.", self.current),
        }
    }

    /// Whether an update is on its way in.
    pub fn busy(&self) -> bool {
        matches!(self.step, Some(Step::Downloading(_) | Step::Installing))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_newer_version_shows_until_its_put_off() {
        let mut s = State { latest: Some("9.0.0".into()), can_update: true, ..State::default() };
        assert_eq!(s.offered(), Some("9.0.0"));
        s.put_off = Some("9.0.0".into());
        assert_eq!(s.offered(), None);
        s.latest = Some("9.1.0".into());
        assert_eq!(s.offered(), Some("9.1.0"), "a still newer one shows again");
        s.can_update = false;
        assert_eq!(s.offered(), None);
    }

    #[test]
    fn the_line_says_where_the_update_is() {
        let mut s = State { current: "2.0.0".into(), ..State::default() };
        assert_eq!(s.line("2.1.0"), "Workstation 2.1.0 is out. You have 2.0.0.");
        s.step = Some(Step::Downloading(Some(0.4)));
        assert_eq!(s.line("2.1.0"), "Downloading Workstation 2.1.0 40%");
        s.step = Some(Step::Downloading(None));
        assert_eq!(s.line("2.1.0"), "Downloading Workstation 2.1.0");
    }
}
