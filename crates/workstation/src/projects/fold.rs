//! Fold: what's inside a project, opening and closing under its row. It unfolds while it bleeds in like ink on wet paper,
//! and the ink runs and washes away before it folds shut (iro-ui's ink bleed). With motion reduced in the system, iro-ui
//! fades or skips it by itself.

// ── Imports ───────────────────────────────
use std::time::Duration;

use iro_ui::WindowEffect;
use iro_ui::paint::{anim, transition};
use iro_ui::rune::{El, Live, Tx, col};
use iro_ui::style::Look;

use super::State;
use crate::theme::part;

// ── Constants ─────────────────────────────
// Made for whole windows, the ink is slow for a list row: these keep an opening under a second and a closing shorter.
const OPEN_SPEED: f32 = 1.8;
const CLOSE_SPEED: f32 = 2.6;

// ── Types ─────────────────────────────────
/// How long a fold takes in the look's motion mode, in seconds.
#[derive(Clone, Copy)]
pub struct Times {
    open: f64,
    close: f64,
    /// Folding shut, once the ink is gone.
    shut: f64,
}

/// A fold that's opening or closing.
pub struct Fold {
    opening: bool,
    started: f64,
    times: Times,
    progress: Live<f32>,
    /// Whether it has its height: from the frame after it opens, until the ink is gone.
    tall: bool,
    round: u32,
}

// ── Public API ────────────────────────────
impl Times {
    pub fn of(look: &Look) -> Times {
        let height = transition(&part(look, "div", &[MOTION]).rest, "height");
        Times {
            open: WindowEffect::InkBleed.seconds(look, true, OPEN_SPEED),
            close: WindowEffect::InkBleed.seconds(look, false, CLOSE_SPEED),
            shut: height.map_or(0.0, |(seconds, _)| f64::from(seconds)),
        }
    }
}

const MOTION: (&str, &str) = ("transition", "height var(--iro-dur) var(--iro-ease)");

/// Opens the project at `path`, or closes it; halfway, it turns around.
pub fn toggle(list: &mut State, path: &str, times: Times, tx: &mut Tx) {
    let opening = !list.expanded.remove(path);
    if opening {
        list.expanded.insert(path.to_string());
    }
    let before = list.folds.remove(path);
    // A closing one still has its height; a new one gets it on the next frame, so it grows into it.
    let (tall, round) = before.map_or((!opening, 0), |fold| (fold.tall, fold.round + 1));
    let fold = Fold { opening, started: tx.clock(), times, progress: Live::new(0.0), tall, round };
    list.folds.insert(path.to_string(), fold);
    tx.wake_after(Duration::ZERO);
}

/// Moves the folds on; says whether the list changed.
pub fn poll(list: &mut State, now: f64, tx: &mut Tx) -> bool {
    let mut changed = false;
    list.folds.retain(|_, fold| {
        let (spent, ink) = (now - fold.started, if fold.opening { fold.times.open } else { fold.times.close });
        let over = spent >= ink;
        fold.progress.set(if over { 1.0 } else { (spent / ink) as f32 });
        let tall = fold.opening || !over;
        changed |= tall != fold.tall;
        fold.tall = tall;
        let playing = !over || !fold.opening && spent < ink + fold.times.shut;
        changed |= !playing;
        playing
    });
    if !list.folds.is_empty() {
        tx.wake_after(Duration::ZERO);
    }
    changed
}

/// What's inside the project at `path`, as far as it's open: `inside` draws it. `size` is how big it is drawn, and
/// `width` how wide it is.
pub fn build(
    list: &State,
    look: &Look,
    path: &str,
    width: f32,
    size: Option<[f32; 2]>,
    inside: impl FnOnce() -> El,
) -> Option<El> {
    let fold = list.folds.get(path);
    if fold.is_none() && !list.expanded.contains(path) {
        return None;
    }
    // iro-ui's effect fits what it plays on, so a full width has nothing to fill there.
    let inside = inside().w(width).key(inside_key(path));
    let height = anim(transition(&part(look, "div", &[MOTION]).rest, "height"));
    let content = match fold {
        Some(fold) => {
            let effect = WindowEffect::InkBleed;
            let (played, speed) = if fold.opening {
                (effect.open(fold.round), OPEN_SPEED)
            } else {
                (effect.close(fold.round), CLOSE_SPEED)
            };
            let [w, h] = size.unwrap_or([320.0, 200.0]);
            played.speed(speed).size(w, h).progress(&fold.progress).build(look, inside)
        }
        None => iro_ui::window_effect::shown(inside),
    };
    let tall = fold.is_none_or(|fold| fold.tall);
    Some(col().w_full().clip_y().animated_height_auto(tall, height).child(content).key(format!("{path}-fold")))
}

/// The key of what's inside, to read its size with.
pub fn inside_key(path: &str) -> String {
    format!("{path}-inside")
}
