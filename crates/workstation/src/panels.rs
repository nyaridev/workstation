//! Panels: the widths the side panels were dragged to, kept for the next start.

// ── Imports ───────────────────────────────
use std::time::Duration;

use iro_ui::Sheet;
use iro_ui::rune::Tx;
use workstation_core::settings;

use crate::app::App;

// ── Constants ─────────────────────────────
/// A width is saved once it has stayed the same this long, not at every step of a drag.
const SETTLED: Duration = Duration::from_millis(400);

// ── Types ─────────────────────────────────
/// A panel whose width changed and isn't saved yet, and since when it's been the same.
pub struct Resized {
    panel: &'static str,
    since: Option<f64>,
}

// ── Public API ────────────────────────────
/// Lets `panel` be dragged wider or narrower, and opens it as wide as it was left, or `usual` points.
pub fn resizable<'a>(sheet: Sheet<'a>, s: &App, panel: &'static str, usual: f32) -> Sheet<'a> {
    let width = s.settings.panel_widths.get(panel).map_or(usual, |width| *width as f32);
    sheet.width(Some(width)).on_resize(move |s: &mut App, width| {
        let widths = &mut s.settings.panel_widths;
        match width {
            Some(width) => widths.insert(panel.into(), width as u32),
            None => widths.remove(panel),
        };
        s.resized = Some(Resized { panel, since: None });
    })
}

/// Saves a width once it settles.
pub fn poll(s: &mut App, now: f64, tx: &mut Tx) {
    let Some(resized) = &mut s.resized else { return };
    let wait = SETTLED.as_secs_f64() - (now - *resized.since.get_or_insert(now));
    if wait > 0.0 {
        tx.wake_after(Duration::from_secs_f64(wait));
        return;
    }
    let panel = resized.panel;
    s.resized = None;
    let width = s.settings.panel_widths.get(panel).copied();
    // One that can't be saved only costs the width at the next start.
    s.jobs.run("save panel width", move |config| settings::set_panel_width(&config, panel, width), |_, _, _| {});
}
