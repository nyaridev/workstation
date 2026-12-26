//! Shell: the whole window. The header, under it the notices, then the selected view, on the backdrop. Until a workstation
//! is listed, the first-run screen takes the views' place.

mod confirm;
mod header;
mod notice;

// ── Imports ───────────────────────────────
use iro_ui::rune::{Cx, El, ScrollSpec, col, row};
use iro_ui::style::Look;
use iro_ui::{Backdrop, BannerTone, Button, EmptyState, ProgressBar, Size, Spinner, Toaster, Variant, icons};

pub use confirm::Confirm;
pub use header::{HEIGHT, TRAFFIC_LIGHTS};
pub use notice::Notice;

use crate::app::{App, View};
use crate::system::edge;
use crate::theme::{self, color, plain, px, words};
use crate::update::{Step, install_button};
use crate::{history, milestones, projects, settings, workstations};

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
                      there are kept as they are.",
        confirm: "Set it up",
        variant: Variant::Primary,
        busy: s.workstations.setting_up,
    };
    question.build(look, layer, |s: &mut App| s.workstations.pending_setup = None, workstations::confirm_setup);
}

// ── Public API ────────────────────────────
/// The window's view.
pub fn view(s: &App, cx: &mut Cx<App>) -> El {
    let look = theme::look(s, cx);
    // The window's edge follows its background, light or dark.
    edge::paint(color(&*look, "--iro-bg"));
    let mut layer = Vec::new();
    let backdrop = Backdrop::new();
    let backdrop = if s.settings.look.liquid_background { backdrop.liquid(&[]) } else { backdrop };
    let (width, _) = cx.window_size();

    let mut window =
        col().w_full().h_full().child(backdrop.build(&look)).child(header::header(s, &look, cx.is_maximized(), width));
    window = if s.workstations.listing.is_none() {
        window.child(center(&look, status(s, &look).unwrap_or_else(|| Spinner::new().build(&*look))).key("loading"))
    } else if s.workstations.current().is_none() {
        window.children(update(s, &look)).child(first_run(s, &look).key("first-run"))
    } else {
        let in_settings = s.view == View::Settings;
        // Hidden, not gone, while Settings shows, so coming back finds it scrolled as it was.
        let list = projects::view(s, cx, &look, &mut layer).hidden(in_settings).key("projects");
        let page = in_settings.then(|| settings::view(s, &look, &mut layer));
        window.children(update(s, &look)).children(status(s, &look)).child(list).children(page)
    };

    history::view(s, &look, &mut layer);
    milestones::view(s, &look, &mut layer);
    projects::dialogs(s, &look, &mut layer);
    settings::dialogs(s, &look, &mut layer);
    setup_dialog(s, &look, &mut layer);
    Toaster::new("toasts", &s.toasts).on_change(|s: &mut App| &mut s.toasts, |_, _, _| {}).build(&*look, &mut layer);
    iro_ui::root(&look, window, layer)
}

#[cfg(test)]
mod tests;
