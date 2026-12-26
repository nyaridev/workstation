//! Workstation: lists every project of a WORKSTATION folder and watches for changes. Only wires things up; each part is
//! its own module.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
#[cfg(any(test, debug_assertions))]
mod fake;
mod history;
mod milestones;
mod panels;
mod preferences;
mod projects;
mod settings;
mod shell;
mod system;
mod theme;
mod update;
mod when;
mod workstations;

use iro_ui::rune::{self, AppSpec, Titlebar};
use workstation_core::settings::{Look, Settings, load};

use app::{App, Frame, Jobs};
use system::{edge, start, tray};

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
        return;
    }
    let config = config::dir();
    let settings = if rune::is_headless() { Settings::default() } else { load(&config) };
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
    let mut icon = None;
    // A picture shows its scene, not this PC's workstations.
    if !rune::is_headless() {
        icon = tray::add(handle.clone()).map_err(|error| eprintln!("workstation: no tray icon: {error}")).ok();
        if start::at_sign_in() {
            window = window.windowless();
            // Without "Close to tray" the window is where the app lives, so it waits in the taskbar.
            if !settings.preferences.close_to_tray || icon.is_none() {
                handle.show();
                handle.minimize();
            }
        }
        handle.update(App::start);
    }
    if frame == Frame::Custom {
        window = window.on_window(edge::attach);
    }
    window
        .init(move || App::new(Jobs::new(handle, config), settings, frame))
        .args(config::others())
        .centered()
        // Whether closing the window ends the app is `app::closed`'s call. Not `release_gpu_when_closed`: this Rune
        // stops on an assertion when a window closed that way changes, as the watcher makes it do.
        .keep_running()
        .on_close(app::closed)
        .on_focus(app::focused)
        // The background flows all the time: at a fast display's full rate that keeps a core busy for nothing seen.
        .ambient_fps(60.0)
        // The backdrop compiles in the background once the first frame is up.
        .prewarm_shaders(iro_ui::shader_specs())
        .run();
    drop(icon);
}
