# Builds and releases

- Releases are built by `.github/workflows/release.yml` from a `v*` tag, into a draft GitHub release; publishing the
  draft makes it the update. `build.bat` makes only the Windows installer, unsigned, for a local try.
- **Installers** are described in `electron-builder.yml`. An update's file names must keep matching what
  `scripts/sign-release.mjs` signs.
- **The app only takes updates signed with the owner's key.** The public half is in `electron/core/release.ts`. The
  private half is never in the repo: it's the `TAURI_SIGNING_PRIVATE_KEY` secret (named after the tool that made it) and
  a file the owner keeps. Never change the public key: every installed copy would refuse the next update.
- The signing job installs no dependency, so the key never meets other people's code. Keep it that way.
- **`build/installer.nsh`** is the Windows installer's own part. It hands its start choice to the app in a file the app
  takes once; the app owns the start entry. It also removes the Tauri versions (1.0.1 and older).
- **`check.yml`** runs the build, the checks and the smoke test on Windows, macOS and Linux. A change only one system
  needs still has to pass on the other two.
- **Icons** come from `assets/brand/icon.svg`. `build/` holds the app's (`icon.ico`, `icon.icns`, `icon.png`) and the
  tray's (`tray.png` at 16 px, `tray@2x.png` at 32 px): redo them all when it changes.
- Test an installer under another name and app id, never over the user's own installed Workstation.
- Creating secrets, pushing tags and publishing releases wait for the owner's yes.
