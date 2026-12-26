//! Pan: a name too long for its column slides to its end while its row is hovered, waits, and starts over. It stays still
//! when motion is reduced.

// ── Imports ───────────────────────────────
use std::time::Duration;

use iro_ui::rune::{Color, El, Live, TextStyle, Tx, row, text};

use super::State;
use crate::app::App;

// ── Constants ─────────────────────────────
/// Points a second, and the seconds added for the waits at both ends.
const SPEED: f32 = 30.0;
const WAITS: f32 = 2.0;
/// The part of a round it slides in; it waits before and after.
const SLIDE: (f32, f32) = (0.2, 0.8);

// ── Types ─────────────────────────────────
/// The hovered row's name.
pub struct Pan {
    key: String,
    /// When it started to slide and how far it goes, once measured.
    slide: Option<(f64, f32)>,
    offset: Live<[f32; 2]>,
}

// ── Private helpers ───────────────────────
fn box_key(key: &str) -> String {
    format!("{key}-name")
}

fn text_key(key: &str) -> String {
    format!("{key}-name-text")
}

/// How far a name with `hidden` points out of sight has slid after `spent` seconds.
fn slid(spent: f32, hidden: f32) -> f32 {
    let round = WAITS + hidden / SPEED;
    let part = (spent % round) / round;
    hidden * ((part - SLIDE.0) / (SLIDE.1 - SLIDE.0)).clamp(0.0, 1.0)
}

// ── Public API ────────────────────────────
/// The name in its row: an ellipsis when it's too long, all of it while it slides.
pub fn name(list: &State, key: &str, name: &str, font: TextStyle, color: Color) -> El {
    let name = text(name.to_string()).font(font).color(color).key(text_key(key));
    let holder = row().min_w(0.0).shrink().clip_x().key(box_key(key));
    match list.pan.as_ref().filter(|pan| pan.key == key) {
        Some(pan) => holder.child(name.live_offset(&pan.offset)),
        None => holder.child(name.truncate().shrink()),
    }
}

/// Follows the pointer onto a row and off it.
pub fn hover(key: String) -> impl Fn(&mut App, bool, &mut Tx) {
    move |s, on, tx| {
        let now = &mut s.projects.pan;
        if on {
            *now = Some(Pan { key: key.clone(), slide: None, offset: Live::new([0.0, 0.0]) });
            tx.wake_after(Duration::ZERO);
        } else if now.as_ref().is_some_and(|pan| pan.key == key) {
            *now = None;
        }
    }
}

/// Moves the hovered name on, once it's known to be too long.
pub fn poll(list: &mut State, now: f64, tx: &mut Tx) {
    let Some(pan) = &mut list.pan else { return };
    match pan.slide {
        None => {
            let (key, full) = (box_key(&pan.key), text_key(&pan.key));
            tx.read_layout(full, move |_: &mut App, full, tx| {
                tx.read_layout(key.clone(), move |s: &mut App, shown, tx| {
                    let (Some([_, _, full, _]), Some([_, _, shown, _])) = (full, shown) else { return };
                    let pan = s.projects.pan.as_mut().filter(|pan| box_key(&pan.key) == key && pan.slide.is_none());
                    if let Some(pan) = pan.filter(|_| full > shown + 0.5) {
                        pan.slide = Some((tx.clock(), full - shown));
                        tx.wake_after(Duration::ZERO);
                    }
                });
            });
        }
        Some((started, hidden)) => {
            pan.offset.set([-slid((now - started) as f32, hidden), 0.0]);
            tx.wake_after(Duration::ZERO);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_waits_at_both_ends_of_a_round() {
        // 60 points out of sight: four seconds a round.
        assert_eq!(slid(0.7, 60.0), 0.0);
        assert_eq!(slid(2.0, 60.0), 30.0);
        assert_eq!(slid(3.5, 60.0), 60.0);
        assert_eq!(slid(4.5, 60.0), 0.0);
    }
}
