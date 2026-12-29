//! Pan: a name too long for its column rolls to its end while the pointer rests on its row, waits, rolls back and starts
//! over; once the pointer leaves it goes back to its start. It stays still when motion is reduced. A pointer only passing
//! over rows, as they do while the list scrolls under it, redraws nothing: each redraw builds every row in sight.

// ── Imports ───────────────────────────────
use std::time::Duration;

use iro_ui::rune::{Color, Curve, Easing, El, Live, TextStyle, Tx, row, text};

use super::State;
use crate::app::{App, RESTED};

// ── Constants ─────────────────────────────
/// Points a second at an even pace, and the seconds added for starting and stopping gently.
const SPEED: f32 = 45.0;
const EASE: f32 = 0.6;
/// The wait at both ends, in seconds.
const WAIT: f32 = 1.2;
/// How long it takes back to its start once the pointer left; under `REST`, so the next roll starts from there.
const BACK: f32 = 0.25;
/// The pointer rests once it has been on one row this long, in seconds.
const REST: f64 = 0.3;

// ── Types ─────────────────────────────────
/// A row's name, hovered or on its way back.
pub struct Pan {
    key: String,
    stage: Stage,
    offset: Live<[f32; 2]>,
    /// How long it takes to where it's going.
    takes: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    /// The pointer came onto the row then.
    Hovered(f64),
    /// Drawn whole, to see whether it fits.
    Measuring,
    Fits,
    /// Rolls toward one end and waits there, until it turns; `hidden` is how much of it is out of sight.
    Rolling {
        turns: f64,
        hidden: f32,
    },
    /// The pointer left: it's back at its start then.
    Leaving(f64),
}

impl Pan {
    /// Whether its row draws the whole name instead of an ellipsis.
    fn whole(&self) -> bool {
        matches!(self.stage, Stage::Measuring | Stage::Rolling { .. } | Stage::Leaving(_))
    }

    /// Sends it to the end it isn't at; says in how many seconds it turns again.
    fn turn(&mut self, now: f64, hidden: f32) -> f32 {
        let out = self.offset.get()[0] == 0.0;
        self.takes = EASE + hidden / SPEED;
        self.offset.set([if out { -hidden } else { 0.0 }, 0.0]);
        let next = self.takes + WAIT;
        self.stage = Stage::Rolling { turns: now + f64::from(next), hidden };
        next
    }
}

// ── Private helpers ───────────────────────
fn box_key(key: &str) -> String {
    format!("{key}-name")
}

fn text_key(key: &str) -> String {
    format!("{key}-name-text")
}

// ── Public API ────────────────────────────
/// The name in its row: an ellipsis when it's too long, all of it while it rolls.
pub fn name(list: &State, key: &str, name: &str, font: TextStyle, color: Color) -> El {
    let name = text(name.to_string()).font(font).color(color).key(text_key(key));
    let holder = row().min_w(0.0).shrink().clip_x().key(box_key(key));
    match list.pan.iter().chain(&list.leaving).find(|pan| pan.key == key && pan.whole()) {
        Some(pan) => {
            let offset = pan.offset.smooth_with(Curve::tween(pan.takes, Easing::EASE_IN_OUT));
            // Between pixels too: snapped to them, a slow roll steps from one to the next.
            holder.child(name.live_offset(offset).pixel_snap(false).pixel_snap_offset(false))
        }
        None => holder.child(name.truncate().shrink()),
    }
}

/// Follows the pointer onto a row and off it.
pub fn hover(key: String) -> impl Fn(&mut App, bool, &mut Tx) {
    move |s, on, tx| {
        let list = &mut s.projects;
        if !on && list.pan.as_ref().is_none_or(|pan| pan.key != key) {
            return tx.live_only();
        }
        let next = on.then(|| Pan {
            key: key.clone(),
            stage: Stage::Hovered(tx.clock()),
            offset: Live::new([0.0, 0.0]),
            takes: 0.0,
        });
        let before = std::mem::replace(&mut list.pan, next);
        if on {
            // Each row the pointer passes over moves the same wait.
            tx.wake_after_key(RESTED, Duration::from_secs_f64(REST));
        }
        let Some(mut before) = before.filter(Pan::whole) else { return tx.live_only() };
        before.offset.set([0.0, 0.0]);
        before.takes = BACK;
        before.stage = Stage::Leaving(tx.clock() + f64::from(BACK));
        list.leaving.push(before);
        tx.wake_after(Duration::from_secs_f32(BACK));
    }
}

/// Moves the names on; says whether the list changed.
pub fn poll(list: &mut State, now: f64, tx: &mut Tx) -> bool {
    let away = list.leaving.len();
    list.leaving.retain(|pan| {
        let Stage::Leaving(back) = pan.stage else { return false };
        if back > now {
            tx.wake_after(Duration::from_secs_f64(back - now));
        }
        back > now
    });
    let changed = list.leaving.len() < away;
    let Some(pan) = &mut list.pan else { return changed };
    match pan.stage {
        Stage::Hovered(since) => {
            let wait = REST - (now - since);
            if wait > 0.0 {
                tx.wake_after_key(RESTED, Duration::from_secs_f64(wait));
                return changed;
            }
            pan.stage = Stage::Measuring;
            tx.wake_after(Duration::ZERO);
            return true;
        }
        Stage::Measuring => {
            let (key, full) = (box_key(&pan.key), text_key(&pan.key));
            tx.read_layout(full, move |_: &mut App, full, tx| {
                tx.live_only();
                tx.read_layout(key.clone(), move |s: &mut App, shown, tx| {
                    let pan = s.projects.pan.as_mut();
                    let pan = pan.filter(|pan| box_key(&pan.key) == key && pan.stage == Stage::Measuring);
                    let (Some(pan), Some([_, _, full, _]), Some([_, _, shown, _])) = (pan, full, shown) else { return };
                    if full > shown + 0.5 {
                        let next = pan.turn(tx.clock(), full - shown);
                        tx.wake_after(Duration::from_secs_f32(next));
                    } else {
                        pan.stage = Stage::Fits;
                    }
                });
            });
        }
        Stage::Rolling { turns, hidden } => {
            if now >= turns {
                let next = pan.turn(now, hidden);
                tx.wake_after(Duration::from_secs_f32(next));
                // Its length is the same both ways: the row needn't be drawn again.
            } else {
                tx.wake_after(Duration::from_secs_f64(turns - now));
            }
        }
        Stage::Fits | Stage::Leaving(_) => {}
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_rolls_to_its_end_and_back_to_its_start() {
        let mut pan = Pan { key: "a".into(), stage: Stage::Measuring, offset: Live::new([0.0, 0.0]), takes: 0.0 };
        // 90 points out of sight: two seconds at an even pace.
        let next = pan.turn(1.0, 90.0);
        assert_eq!((pan.offset.get(), pan.takes, next), ([-90.0, 0.0], 2.0 + EASE, 2.0 + EASE + WAIT));
        pan.turn(5.0, 90.0);
        assert_eq!(pan.offset.get(), [0.0, 0.0]);
    }
}
