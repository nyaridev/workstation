# ADR-0030: A native app in Rust, on Rune and iro-ui

**Status:** Accepted
**Date:** 2026-12-26

## Context

Workstation walks folders, reads small JSON files, runs `git` and shows a list. Electron gives that one language and
one engine on every system, and carries a whole browser to do it: a 114 MB installer and several processes for an app
that mostly waits in the tray. iro-ui now draws the same clean components natively, on
[Rune](https://github.com/anomalyco/rune), a GPU-drawn Rust framework for Windows, macOS and Linux.

## Decision

- **Two crates.** Cargo itself keeps them apart:
  - `crates/workstation-core/`: the logic, with no window. Functions take plain paths and return a value or an error
    text the user can read.
  - `crates/workstation/`: the window, tray, start entry and updates, over the core.
- **One process.** The window calls the core directly, so there's no bridge to guard. The core still checks every path
  it's given: inside the workstation, and never through a link.
- **Slow reads leave the window's thread:** scans, Git and edit times run as background tasks that hand their result
  back.
- **Rune comes with iro-ui,** at the one revision iro-ui is tested on. A second pin would build two copies of it.
- **Settings stay where they were,** in the same files and format, so every earlier version's settings carry over.
- **The kit is built into the program,** so nothing has to be shipped beside it.

## Options considered

- **Stay on Electron:** proven, with web tooling and live reload in a browser. The size and memory stay too.
- **Go back to Tauri:** small, but two languages, and a different browser engine to check on each system.
- **Another native framework (GPUI, egui, Slint):** iro-ui has no components for them, so the look would be redone by
  hand and drift from the other apps.

## Consequences

- **Easier:** one language from the disk to the screen, one program to ship, and any screen renders to a picture without
  a window, in tests and for agents.
- **Harder:** Rune has no releases yet. A fix in it reaches the app only through an iro-ui update, and an update can
  break the build. No live preview in a browser.
- **Later:** a command-line version for agents can use `workstation-core` as it is.
