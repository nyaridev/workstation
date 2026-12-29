//! Panels: the ones that slide in at the window's right side, the milestones, the git overview, the sizes and what
//! Cleanup looks for, and the widths they were dragged to, kept for the next start.

// ── Imports ───────────────────────────────
use std::rc::Rc;
use std::time::Duration;

use iro_ui::paint::{Looks, decorate, font, ink};
use iro_ui::rune::{Edge, El, Key, KeyEvent, Live, Phase, ScrollSpec, Transition, Tx, col, el, row, text};
use iro_ui::style::Look;
use iro_ui::{Computed, IconButton, IconSize, Node, ResizeAxis, ResizeSide, headless, icons, resize_handle};
use workstation_core::settings::{self, Settings};

use crate::app::{self, App};
use crate::motion::curve;
use crate::preferences;

// ── Constants ─────────────────────────────
/// A width is saved once it has stayed the same this long, not at every press of an arrow key.
const SETTLED: Duration = Duration::from_millis(400);
/// How far an arrow key moves the edge, and with Shift.
const STEP: f32 = 8.0;
const LARGE_STEP: f32 = 48.0;

// ── Types ─────────────────────────────────
#[derive(Clone, Copy, PartialEq)]
pub enum Panel {
    Milestones,
    History,
    Sizes,
    Cleanup,
}

/// How wide each panel is now. A drag changes only this: the panel follows it without the window being drawn again,
/// which takes longer than a frame with a long list behind it.
pub struct Widths {
    milestones: Side,
    history: Side,
    sizes: Side,
    cleanup: Side,
}

struct Side {
    width: Live<f32>,
    /// 1 while its handle is held.
    held: Live<f32>,
}

/// A panel whose width changed and isn't saved yet, and since when it's been the same.
pub struct Resized {
    panel: Panel,
    since: Option<f64>,
}

impl Panel {
    /// What its width is saved under.
    fn name(self) -> &'static str {
        match self {
            Panel::Milestones => "milestones",
            Panel::History => "history",
            Panel::Sizes => "sizes",
            Panel::Cleanup => "cleanup",
        }
    }

    /// Its width in points until it's dragged.
    fn usual(self) -> f32 {
        match self {
            Panel::Milestones | Panel::Sizes => 368.0,
            Panel::Cleanup => 440.0,
            Panel::History => 560.0,
        }
    }

    fn close(self, s: &mut App) {
        match self {
            Panel::Milestones => s.milestones = None,
            Panel::History => s.history = None,
            Panel::Sizes => s.sizes.open = false,
            Panel::Cleanup => s.cleanup.editing = false,
        }
    }
}

impl Widths {
    pub fn new(settings: &Settings) -> Widths {
        let of = |panel: Panel| {
            let saved = settings.panel_widths.get(panel.name());
            Side { width: Live::new(saved.map_or(panel.usual(), |width| *width as f32)), held: Live::new(0.0) }
        };
        Widths {
            milestones: of(Panel::Milestones),
            history: of(Panel::History),
            sizes: of(Panel::Sizes),
            cleanup: of(Panel::Cleanup),
        }
    }

    fn of(&self, panel: Panel) -> &Side {
        match panel {
            Panel::Milestones => &self.milestones,
            Panel::History => &self.history,
            Panel::Sizes => &self.sizes,
            Panel::Cleanup => &self.cleanup,
        }
    }
}

// ── Private helpers ───────────────────────
fn keep(s: &mut App, panel: Panel, tx: &mut Tx) {
    s.resized = Some(Resized { panel, since: None });
    tx.live_only();
    tx.wake_after(Duration::ZERO);
}

/// The panel's inner edge, which drags it wider or narrower; the arrow keys do too, and a double-click or Enter gives
/// its usual width back.
fn grip(s: &App, look: &Look, l: &Looks, panel: Panel, least: f32, most: f32) -> El {
    let fit = move |width: f32| width.min(most).max(least).round();
    // shortcut: iro-ui's own mark fades as soon as the pointer is off the handle, which a quick drag and the panel's least
    // and most width do, and it stays away until the button is up. This one shows all along; drop it once iro-ui's does.
    let node = Node::new(&["div", "iro-resize-grip"]).attr("data-axis", Some("x")).attr("data-side", Some("start"));
    let mark = Looks::of(&l.rest, node).part(Node::new(&["span", "iro-resize-grip-mark"]));
    let shown = s.widths.of(panel).held.smooth_with(curve(look, "--iro-dur"));
    let mark = decorate(el(), &mark).opacity(1.0).fill(ink(&mark.active, "background-color"));
    let mark = row().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).items_center().justify_center().child(mark);
    resize_handle(&l.rest, ResizeAxis::X, ResizeSide::Start)
        .child(mark.live_opacity(shown))
        .key(format!("{}-grip", panel.name()))
        .label("Panel width. Double-click or Enter goes back to the default size")
        .on_drag(move |s: &mut App, drag, tx: &mut Tx| {
            let Side { width, held } = s.widths.of(panel);
            held.set(if drag.phase == Phase::Up { 0.0 } else { 1.0 });
            match drag.phase {
                Phase::Down if drag.clicks == 2 => _ = width.set(panel.usual()),
                Phase::Down => drag.data = width.get(),
                // Under the pointer at once; every other change glides.
                Phase::Move if drag.clicks < 2 => _ = width.snap(fit(drag.data - drag.dx)),
                Phase::Up => return keep(s, panel, tx),
                _ => {}
            }
            tx.live_only();
        })
        .on_key(move |s: &mut App, event: &KeyEvent, tx: &mut Tx| {
            let width = &s.widths.of(panel).width;
            let step = if event.mods.shift { LARGE_STEP } else { STEP };
            match event.key {
                Key::Left => width.set(fit(width.get() + step)),
                Key::Right => width.set(fit(width.get() - step)),
                Key::Enter => width.set(panel.usual()),
                _ => return false,
            };
            keep(s, panel, tx);
            true
        })
}

// ── Public API ────────────────────────────
/// Draws `panel` over the window: its title with `actions` beside the ×, then `body`, which scrolls.
// shortcut: iro-ui's Sheet built again from its nodes: its width only changes by drawing the window again, and it fades
// in place. Go back to it once it takes a `Live` width and slides in as on the web.
pub fn build(
    s: &App,
    look: &Look,
    panel: Panel,
    title: &str,
    actions: impl FnOnce(&Rc<Computed>) -> Vec<El>,
    body: El,
    layer: &mut Vec<El>,
) {
    let name = panel.name();
    let node = Node::new(&["div", "iro-sheet"]).attr("data-side", Some("right")).flag("data-resizable", true);
    let l = Looks::of(look.root(), node);
    let length = |c: &Computed, prop: &str| c.length(prop, 0.0).unwrap_or(0.0);

    let head = l.part(Node::new(&["header", "iro-sheet-header"]));
    let words = head.part(Node::new(&["h2", "iro-sheet-title"]));
    let words_el = text(title.to_string()).font(font(&words.rest)).color(ink(&words.rest, "color")).truncate();
    let beside = head.part(Node::new(&["div", "iro-sheet-actions"]));
    let shut = IconButton::new(&icons::CLOSE, format!("Close {title}")).size(IconSize::Sm).tooltip(false);
    let shut = shut.key(format!("{name}-close")).on_press(move |s: &mut App| panel.close(s));
    let header = decorate(row(), &head)
        .child(decorate(row(), &words).child(words_el))
        .child(decorate(row(), &beside).children(actions(&beside.rest)))
        .child(shut.build(&head.rest));

    let under = Node {
        prev: Some(Box::new(Node::new(&["header", "iro-sheet-header"]))),
        ..Node::new(&["div", "iro-sheet-body"]).nth(1, 2)
    };
    let inside = l.part(under);
    // The room the scrollbar takes stays kept, so the content is as wide whether it scrolls or not.
    let gutter = length(&inside.rest, "--iro-scrollbar-size");
    let inside = decorate(col(), &inside).scroll(ScrollSpec::default()).child(col().w_full().pr(gutter).child(body));

    let (least, most) = (length(&l.rest, "min-width"), l.rest.length("max-width", 0.0).unwrap_or(f32::MAX));
    let slide = Transition::move_edge(Edge::Trailing).fade_last(0.01);
    let content = decorate(col(), &l)
        .shrink()
        .live_width(s.widths.of(panel).width.smooth_with(curve(look, "--iro-dur-slow")))
        .transition(slide)
        .transition_motion(curve(look, "--iro-dur-slow"), curve(look, "--iro-dur"))
        .child(header)
        .child(inside)
        .child(grip(s, look, &l, panel, least, most));
    let place = row()
        .pt(length(&l.rest, "top"))
        .pb(length(&l.rest, "bottom"))
        .pr(length(&l.rest, "right"))
        .items_stretch()
        .justify_end();
    let scrim = decorate(el(), &Looks::of(look.root(), Node::new(&["div", "iro-dialog-backdrop"])));
    headless::Dialog::new(name)
        .open(true)
        .scrim(scrim)
        .layer_box(place)
        .content(content)
        .label(title)
        .on_close(move |s: &mut App| panel.close(s))
        .build(layer);
}

/// Saves a width once it settles.
pub fn poll(s: &mut App, now: f64, tx: &mut Tx) {
    let Some(resized) = &mut s.resized else { return };
    let wait = SETTLED.as_secs_f64() - (now - *resized.since.get_or_insert(now));
    if wait > 0.0 {
        // Each press of an arrow key moves the same wait.
        tx.wake_after_key(app::SETTLED, Duration::from_secs_f64(wait));
        return;
    }
    let panel = resized.panel;
    s.resized = None;
    let width = s.widths.of(panel).width.get();
    let width = (width != panel.usual()).then_some(width as u32);
    match width {
        Some(width) => s.settings.panel_widths.insert(panel.name().into(), width),
        None => s.settings.panel_widths.remove(panel.name()),
    };
    preferences::save(s, None, move |config| settings::set_panel_width(config, panel.name(), width));
}
