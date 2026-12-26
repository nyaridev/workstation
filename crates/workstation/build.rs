//! Gives the Windows program its icon, for Explorer and the taskbar, and its name and version.

use std::path::Path;

use rune_update::win_install::resources::{Resources, embed};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var_os("CARGO_CFG_WINDOWS").is_none() {
        return;
    }
    let (icon, manifest) = (Path::new("../../build/icon.ico"), Path::new("app.manifest"));
    let resources = Resources::new(icon, manifest, "Workstation.exe", env!("CARGO_PKG_VERSION"));
    if let Err(error) = embed(&resources.names("Workstation", "Workstation", "nyaridev")) {
        panic!("{error}");
    }
}
