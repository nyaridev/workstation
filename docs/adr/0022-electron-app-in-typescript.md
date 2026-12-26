# ADR-0022: An Electron app, all in TypeScript

**Status:** Accepted
**Date:** 2026-12-25

## Context

Workstation lists every project in a WORKSTATION folder and watches it for changes. Its work is walking folders,
reading small JSON files and running `git`, on Windows, macOS and Linux. It was a Tauri app: the logic in Rust, the
window in React, shown by whichever browser engine each system has. The owner wants one language and one engine, the
same everywhere.

## Decision

- **Electron,** built with electron-vite. Three parts, each with its own rules:
  - `electron/core/`: the logic, in plain Node. It never imports Electron, so its tests need no window.
  - `electron/main/`: the window, tray, updates and commands, over the core.
  - `src/`: the window's React UI. It only shows what the main process sends.
- `shared/` holds the types both sides use. `scripts/check-boundaries.mjs` checks who imports what.
- **Settings stay where they were,** in the same files and format (`com.nyaridev.workstation` in the system's app data
  folder), so a Tauri version's settings carry over.
- **Slow reads leave the main thread:** scans, Git and edit times run in worker threads. The main thread also moves the
  window, and only starting `git` for each repo already made it stutter.

## Options considered

- **Stay on Tauri:** a 3 MB installer instead of about 110 MB, and less memory. But two languages, and three browser
  engines to check every look in.
- **Keep the Rust logic as a helper program beside Electron:** no port, but still two languages, and a program to build
  and sign for each system.

## Consequences

- **Easier:** one language and one set of types from the disk to the screen; building needs only Node and pnpm.
- **Harder:** a much bigger download. Electron needs regular updates, since it carries its own browser.
- **Later:** a command-line version for agents can use `electron/core/` as it is.
