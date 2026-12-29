//! Header: the mark and name at the left, the pages in the window's middle, Disk space, Settings and the window
//! buttons at the right. It has no fill or line, and it's the title bar: its empty parts move the window, and a right
//! click there opens the window's menu in the app's own look.

// ── Imports ───────────────────────────────
use iro_ui::rune::{El, Icon, Tx, el, icon, row, text};
use iro_ui::style::Look;
use iro_ui::{ContextMenu, IconButton, MenuAction, MenuEntry, Tab, Tabs, TabsVariant, icons};

use super::curtain;
use crate::app::{App, Frame, View};
use crate::theme::{color, face, px};
use crate::{cleanup, sizes};

// ── Constants ─────────────────────────────
/// The header's height in points: a button and the room above and below it.
pub const HEIGHT: f32 = 48.0;
/// Where macOS puts its window buttons: in the middle of the header's height.
pub const TRAFFIC_LIGHTS: (f32, f32) = (16.0, 17.0);

/// The app's mark, drawn in the color it's given.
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
fn brand(look: &Look) -> El {
    let font = face(
        look,
        &[("font-family", "var(--iro-font-display)"), ("font-size", "var(--iro-text-lg)"), ("font-weight", "600")],
    );
    row()
        .gap(px(look, "--iro-space-2"))
        .items_center()
        .child(icon(&MARK, px(look, "--iro-space-4")).color(color(look, "--iro-fg")))
        .child(text("Workstation").font(font).color(color(look, "--iro-fg")))
        .key("brand")
}

/// The pages to switch between; none of them is picked in Settings.
fn pages(s: &App, look: &Look, layer: &mut Vec<El>) -> El {
    let tabs =
        [Tab::new("projects", "Projects").icon(&icons::FOLDERS), Tab::new("cleanup", "Cleanup").icon(&icons::BROOM)];
    let now = match s.view {
        View::Projects => "projects",
        View::Cleanup => "cleanup",
        View::Settings => "",
    };
    let pick = |s: &mut App, page: &str| match page {
        "cleanup" => cleanup::open(s),
        _ => s.view = View::Projects,
    };
    let mut bar =
        Tabs::new("pages", &tabs, now).variant(TabsVariant::Nav).label("Page").on_pick(pick).build(look, layer);
    if now.is_empty() {
        none_picked(&mut bar);
    }
    bar
}

/// Has screen readers say that no page is picked.
/// shortcut: with none picked iro-ui's tabs report the first one as it; take this out once they don't.
fn none_picked(within: &mut El) {
    for child in &mut within.children {
        if child.key_ref() == Some("pages-projects") {
            *child = std::mem::replace(child, el()).checked(false);
            return;
        }
        none_picked(child);
    }
}

/// One end of the header. Both ends take the same room, whatever is in them, so the pages between them stay in the
/// window's middle. Room of its own would add to that: give it to what's inside.
fn side() -> El {
    row().grow(1.0).flex_basis(0.0).min_w(0.0).items_center()
}

fn window_button(look: &Look, glyph: &'static Icon, label: &str, act: fn(&mut App, &mut Tx)) -> El {
    IconButton::new(glyph, label).key(format!("window-{}", label.to_lowercase())).on_press(act).build(look)
}

/// `bar` with the window's menu on a right click.
fn with_menu(s: &App, look: &Look, maximized: bool, bar: El, layer: &mut Vec<El>) -> El {
    let resize = if maximized {
        MenuAction::new("Restore down").icon(&RESTORE)
    } else {
        MenuAction::new("Maximize").icon(&MAXIMIZE)
    };
    let mut entries = vec![
        MenuEntry::Action(resize),
        MenuEntry::Action(MenuAction::new("Minimize").icon(&MINIMIZE)),
        MenuEntry::Separator,
    ];
    if s.workstations.current().is_some() {
        let pages = [
            (View::Projects, MenuAction::new("Projects").icon(&icons::FOLDERS)),
            (View::Cleanup, MenuAction::new("Cleanup").icon(&icons::BROOM)),
            (View::Settings, MenuAction::new("Settings").icon(&icons::SETTINGS)),
        ];
        entries.push(MenuEntry::Action(MenuAction::new("Disk space").icon(&icons::HARD_DRIVE)));
        entries.extend(pages.into_iter().filter(|(view, _)| *view != s.view).map(|(_, page)| MenuEntry::Action(page)));
        entries.push(MenuEntry::Separator);
    }
    let keys = if cfg!(windows) { "Alt F4" } else { "" };
    let close = MenuAction::new("Close").icon(&icons::CLOSE);
    entries.push(MenuEntry::Action(if keys.is_empty() { close } else { close.shortcut(keys) }));
    // Closing only hides the window then.
    if s.settings.preferences.close_to_tray {
        entries.push(MenuEntry::Action(MenuAction::new("Quit Workstation").icon(&icons::POWER)));
    }
    let choose = |s: &mut App, picked: &str| match picked {
        "Disk space" => sizes::open(s),
        "Cleanup" => cleanup::open(s),
        "Settings" => s.view = View::Settings,
        "Projects" => s.view = View::Projects,
        "Minimize" => s.window_act = Some(curtain::minimize),
        "Close" => s.window_act = Some(curtain::close),
        "Quit Workstation" => s.window_act = Some(curtain::quit),
        _ => s.window_act = Some(|_, tx| tx.toggle_maximized()),
    };
    ContextMenu::new("header", &entries, s.window_menu, bar)
        .on_choose(|s: &mut App, at| s.window_menu = at, choose)
        .build(look, layer)
        // Tab goes past it to its buttons.
        .focusable(false)
}

// ── Public API ────────────────────────────
/// The bar across the top of the window.
pub fn header(s: &App, look: &Look, maximized: bool, layer: &mut Vec<El>) -> El {
    let settings = s.view == View::Settings;
    // The buttons sit as far from the window's right edge as from its top.
    let mut end = row().gap(px(look, "--iro-space-1")).items_center().pr(px(look, "--iro-space-2"));
    if s.workstations.current().is_some() {
        end = end.child(
            IconButton::new(&icons::HARD_DRIVE, "Disk space")
                .key("sizes")
                .active(s.sizes.open)
                .loading(sizes::first_time(s))
                .on_press(sizes::open)
                .build(look),
        );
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
            .child(window_button(look, &MINIMIZE, "Minimize", curtain::minimize))
            .child(if maximized {
                window_button(look, &RESTORE, "Restore down", |_, tx| tx.toggle_maximized())
            } else {
                window_button(look, &MAXIMIZE, "Maximize", |_, tx| tx.toggle_maximized())
            })
            .child(window_button(look, &icons::CLOSE, "Close", curtain::close));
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
        .gap(px(look, "--iro-space-4"))
        .child(side().child(row().pl(start).child(brand(look))))
        .children(s.workstations.current().map(|_| pages(s, look, layer)))
        .child(side().justify_end().child(end));
    // The system's own title bar has the system's menu.
    if s.frame == Frame::Native { bar } else { with_menu(s, look, maximized, bar.window_drag(), layer) }
}
