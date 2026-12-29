//! Shell: the whole window. The header, under it the notices, then the selected view. Until a workstation
//! is listed, the first-run screen takes the views' place.

mod confirm;
pub mod curtain;
mod header;
mod notice;
pub mod text_menu;

// ── Imports ───────────────────────────────
use std::time::Duration;

use iro_ui::rune::{Cx, El, Key, KeyEvent, ScrollSpec, Tx, col, el, row};
use iro_ui::style::Look;
use iro_ui::{BannerTone, Button, EmptyState, ProgressBar, Size, Spinner, Toaster, Variant, icons};

pub use confirm::Confirm;
pub use header::{HEIGHT, TRAFFIC_LIGHTS};
pub use notice::Notice;

use crate::app::{App, Frame, SNAPPED, View};
use crate::theme::{self, color, plain, px, words};
use crate::update::{Step, install_button};
use crate::{cleanup, history, milestones, motion, projects, settings, sizes, workstations};

// ── Private helpers ───────────────────────
/// The last error, with an offer to set the folder up when it wasn't a workstation, or the last notice.
fn status(s: &App, look: &Look) -> Option<El> {
    let state = &s.workstations;
    if let Some(error) = &state.error {
        let mut notice = Notice::new(BannerTone::Danger, error);
        if let Some(root) = state.offer_setup.clone() {
            let set_up = Button::new("Set it up as a new workstation").key("offer-setup").size(Size::Sm);
            notice =
                notice.actions([set_up.on_press(move |s: &mut App| s.workstations.pending_setup = Some(root.clone()))]);
        }
        return Some(notice.build(look).key("error"));
    }
    state.notice.as_ref().map(|line| Notice::new(BannerTone::Success, line).build(look).key("notice"))
}

/// The newer version, its download or its error, and what to do about it; nothing until one is out, or once put off.
fn update(s: &App, look: &Look) -> Option<El> {
    let state = &s.update;
    let latest = state.offered()?;
    // The line and the error after it, or the download's bar under it.
    let notice = Notice::with(BannerTone::Accent, |c| {
        let line = plain(c, state.line(latest)).wrap();
        if let Some(Step::Downloading(done)) = state.step {
            let bar = ProgressBar::new(done).label("Downloading the update").build(c);
            return col().child(line).child(bar.w(px(c, "--iro-space-6") * 6.0));
        }
        let gaps = (px(c, "--iro-space-1"), px(c, "--iro-space-3"));
        let error = state.error.as_ref();
        let error = error.map(|e| words(c, e, "--iro-text-sm", "--iro-danger").wrap().selectable(true));
        row().flex_wrap().gaps(gaps.0, gaps.1).items_center().child(line).children(error)
    });
    let mut actions = vec![install_button(state)];
    if !state.busy() {
        let later = Button::new("Later").key("later").size(Size::Sm).variant(Variant::Ghost);
        actions.push(later.on_press(|s: &mut App| s.update.put_off = s.update.latest.clone()));
    }
    Some(notice.actions(actions).build(look).key("update"))
}

/// What fills the window when there's no view to show, in its middle.
pub fn center(look: &Look, content: El) -> El {
    let pad = px(look, "--iro-space-6");
    let column = col().w_full().px(pad).py(pad).items_center().justify_center().grow(1.0).child(content);
    col().w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec::default()).child(column)
}

/// `field`, a built text field, with `act` on Enter.
// shortcut: iro-ui's TextField has only `on_commit`, which also comes when the field is left; use its own Enter once it
// has one.
pub fn on_enter(field: El, act: impl Fn(&mut App, &mut Tx) + 'static) -> El {
    // The input inside keeps its keys to itself, so they're heard on the way in.
    field.on_key_preview(move |s: &mut App, event: &KeyEvent, tx: &mut Tx| {
        let entered = event.key == Key::Enter;
        if entered {
            act(s, tx);
        }
        entered
    })
}

/// Offers to add an existing workstation or set up a new one.
fn first_run(s: &App, look: &Look) -> El {
    let screen = EmptyState::new("Workstation").icon(&icons::FOLDERS).action(|c| {
        vec![
            Button::new("Add a workstation")
                .key("add-workstation")
                .variant(Variant::Primary)
                .on_press(|_: &mut App, tx: &mut _| workstations::add(tx))
                .build(c),
            Button::new("Set up a new one")
                .key("set-up-workstation")
                .on_press(|_: &mut App, tx: &mut _| workstations::set_up(tx))
                .build(c),
        ]
    });
    let column = col().max_w(512.0).gap(px(look, "--iro-space-4")).child(screen.build(look));
    center(look, column.children(status(s, look)))
}

fn setup_dialog(s: &App, look: &Look, layer: &mut Vec<El>) {
    let Some(root) = &s.workstations.pending_setup else { return };
    let question = Confirm {
        key: "setup",
        title: format!("Set up a workstation in {}?", root.display()),
        description: "This adds the starter folders, rules and the .workstation file that marks it. Files already \
                      there are kept as they are."
            .into(),
        confirm: "Set it up",
        variant: Variant::Primary,
        busy: s.workstations.setting_up,
    };
    question.build(look, layer, |s: &mut App| s.workstations.pending_setup = None, workstations::confirm_setup);
}

/// The window with the look's own round corners and a hairline along them, over the transparent one the system gives it:
/// the system draws no edge there (`system::edge`). Without a `radius` it's what it is.
fn corners(look: &Look, window: El, radius: f32) -> El {
    let line = el().radius(radius).border(1.0, color(look, "--iro-line-strong")).inert();
    let line = line.pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).key("hairline");
    let window = window.clip_rounded(radius).key("rounded");
    let edge = (radius > 0.0).then_some(line);
    el().w_full().h_full().child(window).children(edge)
}

// ── Public API ────────────────────────────
/// The window's view. Reading `cx.window_size()` runs it again at every step of a resize, which takes longer than laying
/// out what's there: so it's read only while something is open over the window, which can be as wide as that.
pub fn view(s: &App, cx: &mut Cx<App>) -> El {
    if s.follows_size.get() {
        let (width, height) = cx.window_size();
        iro_ui::set_viewport(width, height);
    }
    let look = theme::look(s.settings.look.theme, cx);
    let mut layer = Vec::new();
    let between = projects::between(&look);
    s.spread.fit(None, between);

    let header = header::header(s, &look, cx.is_maximized(), &mut layer);
    let mut window = col().w_full().h_full().child(header);
    window = if s.workstations.listing.is_none() {
        window.child(center(&look, status(s, &look).unwrap_or_else(|| Spinner::new().build(&*look))).key("loading"))
    } else if s.workstations.current().is_none() {
        window.children(update(s, &look)).child(first_run(s, &look).key("first-run"))
    } else {
        // Hidden, not gone, while another page shows, so coming back finds it scrolled as it was.
        let list = projects::view(s, &look, &mut layer).hidden(s.view != View::Projects).key("projects");
        let page = match s.view {
            View::Projects => None,
            View::Cleanup => Some(motion::page(&look, "cleanup-view", cleanup::view(s, &look))),
            View::Settings => Some(motion::page(&look, "settings-view", settings::view(s, &look))),
        };
        window
            .child(motion::fold(&look, "update-fold", update(s, &look)))
            .child(motion::fold(&look, "status-fold", status(s, &look)))
            .child(list)
            .children(page)
    };

    history::view(s, &look, &mut layer);
    milestones::view(s, &look, &mut layer);
    sizes::view(s, &look, &mut layer);
    cleanup::dialogs(s, &look, &mut layer);
    projects::dialogs(s, &look, &mut layer);
    settings::dialogs(s, &look, &mut layer);
    setup_dialog(s, &look, &mut layer);
    window = window.children(text_menu::view(s, &look, &mut layer));
    Toaster::new("toasts", &s.toasts).on_change(|s: &mut App| &mut s.toasts, |_, _, _| {}).build(&*look, &mut layer);
    let open = !layer.is_empty();
    if open && !s.follows_size.get() {
        cx.window_size();
    }
    s.follows_size.set(open);
    let spread = s.spread.clone();
    let window = window.key("window").on_layout_any(move |[_, _, width, height], tx| {
        iro_ui::set_viewport(width, height);
        spread.fit(Some(width), between);
        tx.live_only();
        // Windows says whether it snapped the window only once that's done. Each step of a resize moves the same wait.
        tx.wake_after_key(SNAPPED, Duration::from_millis(100));
    });
    let rounded = cfg!(windows) && s.frame == Frame::Custom && !s.snapped && !cx.is_maximized();
    let radius = if rounded { px(&*look, "--iro-radius-2xl") } else { 0.0 };
    let window = corners(&look, iro_ui::root(&look, window, layer), radius);
    curtain::draw(s, &look, cx, radius, window)
}

#[cfg(test)]
mod tests;
