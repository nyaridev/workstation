# Builds and releases

- Releases are built by `.github/workflows/release.yml` from a `v*` tag, into a draft GitHub release; publishing the
  draft makes it the update. `build.bat` makes only the Windows installer, unsigned, for a local try.
- **Only a build with the `installed` feature** updates itself and touches what starts with the system. A plain
  `cargo build` or `cargo run` never does.
- **Installers:** `build/installer.nsi` (NSIS) on Windows, `rune bundle` on macOS and Linux, with its names in
  `crates/workstation/Cargo.toml`. The app finds its installer by the names `release.yml` gives them
  (`crates/workstation-core/src/release.rs`): change both together.
- **The app only takes updates signed with the owner's key.** The public half is in
  `crates/workstation-core/src/release.rs`. The private half is never in the repo: it's the
  `TAURI_SIGNING_PRIVATE_KEY` secret (named after the tool that made it) and a file the owner keeps. Never change the
  public key: every installed copy would refuse the next update.
- The signing job installs no dependency, so the key never meets other people's code. Keep it that way.
- **The Windows installer** hands its start choice to the app in a file the app takes once; the app owns the start
  entry. It also removes the Tauri versions (1.0.1 and older). Its Start shortcut keeps the app's id they gave it:
  Windows gives the running app the id of that shortcut, and icons pinned since then have it. `build.bat` first runs
  `scripts/test-installer.py`, which installs, updates, replaces a Tauri version and uninstalls under a name of its own.
- **`check.yml`** runs the checks on Windows, macOS and Linux. A change only one system needs still has to pass on the
  other two.
- **Icons** come from `assets/brand/icon.svg`: one shape without a background, black on light and white on dark. Redo
  everything in `build/` and the mark in both banners when it changes, with the rows on whole pixels up to 48 px:
  - `icon.ico`, `icon.icns`, `icon.png` and `tray-edged*.png` (Linux) can't follow a theme, so they're white with a thin
    black edge.
  - `tray.png` (16 px) and `tray@2x.png` (32 px) are black; Windows and macOS turn them white on a dark bar.
  - `taskbar-black.png` and `taskbar-white.png` (128 px) are the running window's on Windows.
- Test an installer and an update under another name, id and key, never over the user's own installed Workstation: build
  with `WORKSTATION_TEST_ID`, `WORKSTATION_TEST_KEY` and `WORKSTATION_TEST_RELEASES` set, and pass `installer.nsi` the
  same id as `/DID` and `/DENTRY`, and a `/DNAME`. Only a debug build takes a plain `http://127.0.0.1` address.
- Creating secrets, pushing tags and publishing releases wait for the owner's yes.
