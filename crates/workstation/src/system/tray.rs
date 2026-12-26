//! Tray: Workstation's icon while it runs. A click shows the window; its menu opens or quits the app.

// ── Imports ───────────────────────────────
use iro_ui::rune::{AppHandle, Tray, TrayError, TrayEvent, TrayIcon, TrayItem, TraySpec};

use crate::app::App;
use crate::config;

// ── Constants ─────────────────────────────
const ICON: &[u8] = include_bytes!("../../../../build/tray.png");
const LARGE_ICON: &[u8] = include_bytes!("../../../../build/tray@2x.png");

// ── Public API ────────────────────────────
/// Adds the icon; it stays for as long as the answer is kept.
pub fn add(window: AppHandle<App>) -> Result<Tray, TrayError> {
    let icon = TrayIcon::from_png(ICON)?.with_representation(TrayIcon::from_png(LARGE_ICON)?);
    let menu = vec![TrayItem::action("open", "Open Workstation"), TrayItem::action("quit", "Quit Workstation")];
    let spec = TraySpec::new(config::ID, "Workstation", icon).tooltip("Workstation").menu(menu);
    Tray::new(spec, move |event| match event {
        TrayEvent::Activate { token: Some(token) } => window.activate(token),
        TrayEvent::Activate { token: None } => window.open(),
        TrayEvent::Menu(id) if id == "open" => window.open(),
        TrayEvent::Menu(id) if id == "quit" => window.quit(),
        _ => {}
    })
}
