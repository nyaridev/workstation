//! Workstation: lists every project of a WORKSTATION folder and watches for changes. Only wires things up; each part is
//! its own module.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod cleanup;
mod config;
#[cfg(any(test, debug_assertions))]
mod fake;
mod history;
mod milestones;
mod motion;
mod panels;
mod preferences;
mod projects;
mod settings;
mod shell;
mod sizes;
mod system;
mod theme;
mod update;
mod when;
mod workstations;

use iro_ui::rune::{self, AppSpec, Titlebar};
use workstation_core::settings::{Look, Settings, load};

use app::{App, Frame, Jobs};
use shell::curtain;
use system::taskbar::{self, Pick};
use system::{edge, start, taskbar_icon, tray, tray_menu};

// ── Constants ─────────────────────────────
const SIZE: (f32, f32) = (1200.0, 780.0);
const MIN_SIZE: (f32, f32) = (820.0, 560.0);

/// The window's states on made-up data, for pictures and checks: `cargo run -- --scene empty --snap empty.png`.
#[cfg(debug_assertions)]
const SCENES: &[app::Scene] = fake::SCENES;
#[cfg(not(debug_assertions))]
const SCENES: &[app::Scene] = &[];

// ── Private helpers ───────────────────────
// The frame for this system: its own when the look asks for it, else overlay on macOS and custom elsewhere.
fn frame_for(look: &Look) -> Frame {
    match look.native_frame {
        true => Frame::Native,
        false if cfg!(target_os = "macos") => Frame::Overlay,
        false => Frame::Custom,
    }
}

fn main() {
    rune::set_app_id(config::ID);
    // The icon `build.rs` puts in the program.
    #[cfg(windows)]
    rune::set_app_icon_resource(1);
    // A second start brings the running copy forward and ends here.
    if !rune::is_headless() && !rune::single_instance(&config::instance()) {
        // From a terminal this looks like the new build opening, while it's the running copy's window.
        eprintln!("workstation: another copy is running, so this start went to it. Quit it from its tray icon first.");
        return;
    }
    let picked = taskbar::picked(std::env::args());
    // There's no running copy to quit.
    if picked == Some(Pick::Quit) {
        return;
    }
    let config = config::dir();
    let saved = if rune::is_headless() { Ok(Settings::default()) } else { load(&config) };
    let unread = saved.as_ref().err().cloned();
    let settings = saved.unwrap_or_default();
    let frame = frame_for(&settings.look);

    let mut window = rune::App::new(AppSpec {
        min_size: Some(MIN_SIZE),
        scenes: SCENES,
        fonts: iro_ui::fonts::FILES,
        families: iro_ui::fonts::FAMILIES,
        poll: Some(app::poll),
        ..AppSpec::without_init("Workstation", SIZE, shell::view)
    });
    if frame != Frame::Native {
        let (x, y) = shell::TRAFFIC_LIGHTS;
        let bar = Titlebar::new(shell::HEIGHT).traffic_lights(x, y).controls(frame == Frame::Overlay);
        window = window.titlebar(bar);
    }
    let handle = window.handle();
    let menu = cfg!(windows).then(|| tray_menu::add(&mut window));
    let mut icon = None;
    // A picture shows its scene, not this PC's workstations.
    if !rune::is_headless() {
        icon = tray::add(handle.clone(), menu).map_err(|error| eprintln!("workstation: no tray icon: {error}")).ok();
        if start::at_sign_in() {
            window = window.windowless();
            // Without "Close to tray" the window is where the app lives, so it waits in the taskbar.
            if !settings.preferences.close_to_tray || icon.is_none() {
                handle.show();
                handle.minimize();
            }
        }
        handle.update(App::start);
        if let Some(error) = unread {
            handle.update(|s, tx| s.fail("Couldn't read the settings", error, tx));
        }
        if let Some(picked) = picked {
            handle.update(|s, tx| app::pick(s, picked, tx));
        }
    }
    let app = handle.clone();
    window
        .on_window(move |window: &rune::WindowHandle| {
            taskbar_icon::attach(window);
            if frame == Frame::Custom {
                let app = app.clone();
                edge::attach(window, move || app.update(curtain::minimize));
            }
        })
        // The view rounds the window's corners, larger than the system's, and leaves the rest of them open.
        .transparent(cfg!(windows) && frame == Frame::Custom)
        // What's inside keeps step with the window's edge while it's dragged; without this the two reach the screen apart
        // and it shakes. `RUNE_RESIZE_SYNC=0` turns it off, to compare. A transparent window, as the app's own frame
        // on Windows, goes without it.
        .resize_sync(rune::ResizeSync::On)
        .init(move || {
            let mut app = App::new(Jobs::new(handle, config), settings, frame);
            if cfg!(windows) && frame == Frame::Custom {
                app.curtain = curtain::State::away();
            }
            app
        })
        .prewarm_shaders(curtain::shader())
        .on_visibility(curtain::seen)
        .on_close_request(curtain::asked)
        .args(config::others())
        .centered()
        // Whether closing the window ends the app is `app::closed`'s call. Not `release_gpu_when_closed`: this Rune
        // stops on an assertion when a window closed that way changes, as the watcher makes it do.
        .keep_running()
        .on_close(app::closed)
        .on_focus(app::focused)
        .on_open_args(app::started_again)
        // The right-click menus of text are the app's own too; macOS's have more in them.
        .in_window_popup_menus(cfg!(windows))
        .on_field_menu(shell::text_menu::field)
        .on_popup_menu(shell::text_menu::selection)
        .run();
    drop(icon);
}
