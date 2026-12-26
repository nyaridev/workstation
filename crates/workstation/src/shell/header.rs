//! Header: the mark and name (Home) at the left, Settings and the window buttons at the right. It has no fill or line, so
//! the backdrop runs under it, and it's the title bar: its empty parts move the window.

// ── Imports ───────────────────────────────
use iro_ui::rune::{El, Icon, Tx, icon, row, text};
use iro_ui::style::Look;
use iro_ui::{IconButton, headless, icons, tooltip};

use crate::app::{App, Frame, View};
use crate::theme::{color, face, px};

// ── Constants ─────────────────────────────
/// The header's height in points: a button and the room above and below it.
pub const HEIGHT: f32 = 48.0;
/// Where macOS puts its window buttons: in the middle of the header's height.
pub const TRAFFIC_LIGHTS: (f32, f32) = (16.0, 17.0);
/// Under this window width the name shows as its mark alone.
const NARROW: f32 = 960.0;

/// The app's mark, in its own colors.
static MARK: Icon = Icon::svg("workstation", include_str!("../../../../assets/brand/icon.svg"));

/// The window buttons' drawings, which iro-ui's set doesn't have.
macro_rules! glyph {
    ($name:literal, $path:literal) => {
        Icon {
            name: $name,
            view: 24.0,
            body: concat!(
                "<path fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" ",
                "stroke-linejoin=\"round\" d=\"",
                $path,
                "\"/>"
            ),
        }
    };
}
static MINIMIZE: Icon = glyph!("window-minimize", "M6 12h12");
static MAXIMIZE: Icon =
    glyph!("window-maximize", "M8 6h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2Z");
static RESTORE: Icon = glyph!(
    "window-restore",
    "M7 9h6a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2v-6a2 2 0 0 1 2-2ZM9 9V7a2 2 0 0 1 2-2h6a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2h-2"
);

// ── Private helpers ───────────────────────
fn brand(look: &Look, narrow: bool) -> El {
    let mut name = row()
        .gap(px(look, "--iro-space-2"))
        .items_center()
        .radius(px(look, "--iro-radius-sm"))
        .focus_ring(2.0, 2.0, color(look, "--iro-accent"))
        .child(icon(&MARK, px(look, "--iro-space-5")))
        .key("home");
    if !narrow {
        let font = face(
            look,
            &[("font-family", "var(--iro-font-display)"), ("font-size", "var(--iro-text-lg)"), ("font-weight", "600")],
        );
        name = name.child(text("Workstation").font(font).color(color(look, "--iro-fg")));
    }
    let home = headless::Button::new(name).label("Workstation").on_press(|s: &mut App| s.view = View::Projects);
    tooltip(home.build(), "Home")
}

fn window_button(look: &Look, glyph: &'static Icon, label: &str, act: fn(&mut App, &mut Tx)) -> El {
    IconButton::new(glyph, label).key(format!("window-{}", label.to_lowercase())).on_press(act).build(look)
}

// ── Public API ────────────────────────────
/// The bar across the top of the window, `width` wide.
pub fn header(s: &App, look: &Look, maximized: bool, width: f32) -> El {
    let settings = s.view == View::Settings;
    let mut end = row().gap(px(look, "--iro-space-1")).items_center();
    if s.workstations.current().is_some() {
        end = end.child(
            IconButton::new(&icons::SETTINGS, "Settings")
                .key("settings")
                .active(settings)
                // A second click goes back to the projects.
                .on_press(move |s: &mut App| s.view = if settings { View::Projects } else { View::Settings })
                .build(look),
        );
    }
    if s.frame == Frame::Custom {
        end = end
            .child(window_button(look, &MINIMIZE, "Minimize", |_, tx| tx.minimize()))
            .child(if maximized {
                window_button(look, &RESTORE, "Restore down", |_, tx| tx.toggle_maximized())
            } else {
                window_button(look, &MAXIMIZE, "Maximize", |_, tx| tx.toggle_maximized())
            })
            .child(window_button(look, &icons::CLOSE, "Close", |_: &mut App, tx: &mut Tx| tx.close_window()));
    }

    let start = match s.frame {
        // macOS draws its window buttons over the header's left end.
        Frame::Overlay => px(look, "--iro-space-6") * 2.0 + px(look, "--iro-space-4"),
        _ => px(look, "--iro-space-4"),
    };
    let bar = row()
        .w_full()
        .h(HEIGHT)
        .items_center()
        .justify_between()
        .gap(px(look, "--iro-space-4"))
        .pl(start)
        // The buttons sit as far from the window's right edge as from its top.
        .pr(px(look, "--iro-space-2"))
        .child(brand(look, width < NARROW))
        .child(end);
    if s.frame == Frame::Native { bar } else { bar.window_drag() }
}
