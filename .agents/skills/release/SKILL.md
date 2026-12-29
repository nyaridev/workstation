---
name: release
description: Cut a new Workstation release. Bumps the version, drafts the release notes, runs the checks, commits "release v<version>" and tags it; pushing the tag (which builds the signed installers for Windows, macOS and Linux into a draft GitHub release) and publishing the draft happen only when the user asks. Use when asked for a new version or release.
argument-hint: <version, e.g. 2.1.0>
---

# Release

Cut Workstation $ARGUMENTS. With no version given, ask for one: minor for new or changed behaviour, patch for fixes.
Running copies update themselves from the latest published release, built by `.github/workflows/release.yml`.

1. **Version:** `version` in the root `Cargo.toml`, the only place it's written; `cargo check` carries it into
   `Cargo.lock`.
2. **Release notes.** Draft them in the scratchpad from `git log v<previous>..HEAD`: one sentence on what the version
   brings, then `### 🔴 Before you update`, `### 🟢 New`, `### 🟡 Changed` and `### 🔵 Fixed`, only the ones with something
   in them, with a line per change a user notices: the part in bold, then what was done
   (`**Tray:** Fixed the menu opening off screen`). No install or download steps: they're in the README's Install section, so
   check that it's still right. Show the notes to the user.
3. **Checks.** `python -B scripts/check.py`, then `build.bat` for the Windows installer, then
   `python -B scripts/smoke.py target/release/workstation.exe`. Ask the user to go through the sections of
   `docs/manual-check.md` that the release changes, in the installed app.
4. **Commit and tag.** Commit only the release's files as `release v<version>`, with a body listing what it brings.
   Tag it: `git tag -a v<version> -m "Workstation <version>"`. No AI attribution.
5. **Push, only when the user asks:** `git push origin main`, wait for the Check workflow to pass on all three systems,
   then `git push origin v<version>`. The tag starts the Release workflow; `gh run watch` follows it. It needs the
   `TAURI_SIGNING_PRIVATE_KEY` secret.
6. **Publish, only when the user asks.** The draft must hold every system's installer (`-setup.exe`, `-mac.dmg`,
   `-linux.AppImage`, `-linux.deb`), `release.json` and `release.json.sig`: the app finds an update by the last two and
   refuses an installer they don't vouch for. Then put the notes on it and publish:
   `gh release edit v<version> -R nyaridev/workstation --notes-file <notes> --draft=false --latest`.
   Never mark it a pre-release: the updater only sees the latest release.
