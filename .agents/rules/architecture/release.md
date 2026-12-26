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
  entry. It also removes the Tauri versions (1.0.1 and older).
- **`check.yml`** runs the checks on Windows, macOS and Linux. A change only one system needs still has to pass on the
  other two.
- **Icons** come from `assets/brand/icon.svg`. `build/` holds the app's (`icon.ico`, `icon.icns`, `icon.png`) and the
  tray's (`tray.png` at 16 px, `tray@2x.png` at 32 px): redo them all when it changes.
- Test an installer and an update under another name, id and key, never over the user's own installed Workstation: build
  with `WORKSTATION_TEST_ID`, `WORKSTATION_TEST_KEY` and `WORKSTATION_TEST_RELEASES` set, and pass `installer.nsi` the
  same id as `/DID` and `/DENTRY`, and a `/DNAME`. Only a debug build takes a plain `http://127.0.0.1` address.
- Creating secrets, pushing tags and publishing releases wait for the owner's yes.
