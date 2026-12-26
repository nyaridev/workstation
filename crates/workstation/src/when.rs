//! When: dates as git writes them (`2026-11-08T12:00:00+01:00`), and how long ago something was in words.

// ── Imports ───────────────────────────────
use std::time::{SystemTime, UNIX_EPOCH};

// ── Constants ─────────────────────────────
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const DAY: i64 = 24 * 60 * 60;

// ── Types ─────────────────────────────────
/// A moment as its author's clock showed it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    /// Unix seconds.
    pub at: i64,
    year: i64,
    /// From 1.
    month: i64,
    day: i64,
    hour: i64,
    minute: i64,
}

// ── Private helpers ───────────────────────
/// Days from 1970-01-01 (Howard Hinnant's days_from_civil).
fn days(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
}

// ── Public API ────────────────────────────
impl Moment {
    /// Reads git's strict ISO date; `None` for anything else.
    pub fn parse(iso: &str) -> Option<Moment> {
        let number = |from: usize, to: usize| iso.get(from..to)?.parse::<i64>().ok();
        let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
        let (hour, minute, second) = (number(11, 13)?, number(14, 16)?, number(17, 19)?);
        if !(1..=12).contains(&month) {
            return None;
        }
        let ahead = match iso.get(19..20)? {
            "Z" => 0,
            sign @ ("+" | "-") => {
                let minutes = number(20, 22)? * 60 + number(23, 25)?;
                if sign == "+" { minutes } else { -minutes }
            }
            _ => return None,
        };
        let at = days(year, month, day) * DAY + hour * 3600 + minute * 60 + second - ahead * 60;
        Some(Moment { at, year, month, day, hour, minute })
    }

    fn date(&self) -> String {
        format!("{} {} {}", self.day, MONTHS[self.month as usize - 1], self.year)
    }

    /// The date and time, for a tooltip.
    pub fn full(&self) -> String {
        format!("{}, {}:{:02}", self.date(), self.hour, self.minute)
    }

    /// How long ago it was, then the date.
    pub fn ago(&self, now: i64) -> String {
        ago(self.at, now).unwrap_or_else(|| self.date())
    }
}

/// The time now, in Unix seconds.
pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs() as i64)
}

/// "just now", "5 min ago", "3 h ago", "yesterday", "4 days ago"; `None` past a month.
pub fn ago(at: i64, now: i64) -> Option<String> {
    let minutes = (now - at).div_euclid(60);
    let (hours, days) = (minutes / 60, minutes / (24 * 60));
    Some(match (minutes, hours, days) {
        (..1, ..) => "just now".into(),
        (..60, ..) => format!("{minutes} min ago"),
        (_, ..24, _) => format!("{hours} h ago"),
        (_, _, 1) => "yesterday".into(),
        (_, _, ..30) => format!("{days} days ago"),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_how_long_ago_then_the_date() {
        let now = Moment::parse("2026-11-08T12:00:00Z").unwrap().at;
        let ago = |iso| Moment::parse(iso).unwrap().ago(now);
        assert_eq!(ago("2026-11-08T11:59:40Z"), "just now");
        assert_eq!(ago("2026-11-08T11:15:00Z"), "45 min ago");
        assert_eq!(ago("2026-11-08T07:00:00Z"), "5 h ago");
        assert_eq!(ago("2026-11-07T10:00:00Z"), "yesterday");
        assert_eq!(ago("2026-11-01T12:00:00Z"), "7 days ago");
        assert_eq!(ago("2026-01-01T12:00:00Z"), "1 Jan 2026");
        assert_eq!(ago("2026-11-08T12:30:00Z"), "just now", "a clock that's ahead");
    }

    #[test]
    fn reads_the_time_zone() {
        assert_eq!(Moment::parse("1970-01-01T00:00:00Z").unwrap().at, 0);
        assert_eq!(Moment::parse("2024-02-29T12:00:00+01:00"), Moment::parse("2024-02-29T12:00:00+01:00"));
        assert_eq!(Moment::parse("2024-02-29T12:00:00+01:30").unwrap().at, 1_709_202_600);
        assert_eq!(Moment::parse("2024-02-29T12:00:00-01:30").unwrap().at, 1_709_213_400);
        assert_eq!(Moment::parse("2024-02-29T12:05:00+01:30").unwrap().full(), "29 Feb 2024, 12:05");
        for junk in ["", "yesterday", "2024-13-01T00:00:00Z", "2024-02-29", "2024-02-29T12:00:00"] {
            assert_eq!(Moment::parse(junk), None, "{junk}");
        }
    }
}
