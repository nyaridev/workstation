# AGENTS.md — Workstation

Guide for AI agents working in this repo. It covers only what's specific here.

## What this is

A native desktop app (Rust, on Rune with iro-ui) that oversees one or more WORKSTATION folders: it lists every project in
them, reads each project's `.workstation` file (format and template: `docs/workstation-file.md`), filters them by tags,
and watches for projects being added, moved or removed. The app also carries a starter kit that sets up a new
WORKSTATION. Public: github.com/nyaridev/workstation.

If the user wants a workstation set up rather than the app built ("set up this workstation for me"), don't install
Rust: ask which they mean, recommend the kit, and set it up with `setup-kit.ps1` (`README.md` → "The folder layout, or
the app?"). The new workstation's GitHub owners are the user's own, never this repo's `nyaridev`.

## Commands

| Command | What |
| --- | --- |
| `python -B scripts/check.py` | Lint, format, every test, file sizes and the kit's checks; must pass before a task is done |
| `cargo run` | The real app. It shares its settings with an installed Workstation and only one runs at a time: while another runs, its tray icon included, this start only brings that one forward. Quit it first (`start-dev.bat` does), or add `-- --data-dir <folder>` |
| `cargo build`, then `python -B scripts/smoke.py` | Windows only: starts, closes and restarts the real app on a hidden desktop. Run it after a change to `main.rs`, `system/` or how the window opens and closes |
| `cargo run -- --scene <name> --size 1200x780 --settle --snap <file>.png` | A picture of the window on made-up data (`window.md`) |
| `build.bat` | The Windows installer in `release\`; every system's installers come from a `v*` tag |

Windows opened by a test must not show on the user's screen: use pictures, or `smoke.py`'s hidden desktop. Before a
release, follow `.agents/skills/release/SKILL.md`; `docs/manual-check.md` covers what the tests can't.

## Architecture

The core crate does every disk read and write; the window crate shows it. Why things are the way they are:
`docs/adr/README.md`.

These rules don't load by themselves. Read the ones whose files you're about to change:

| Read `.agents/rules/architecture/` | Before changing |
| --- | --- |
| `overview.md` | anything, `kit/` included |
| `code-organization.md` | any source file |
| `core.md` | `crates/workstation-core/**` |
| `window.md` | `crates/workstation/**` |
| `release.md` | `.github/**`, `build/**`, `build.bat`, `scripts/sign-release.mjs`, `crates/workstation-core/src/release.rs` |
