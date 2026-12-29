# Decisions

Why Workstation is built the way it is: one record per choice that's costly to change. How to work within them is in
`.agents/rules/architecture/`; the plan is in `.workstation`.

| Record | Decides |
| --- | --- |
| [0024](0024-projects-describe-themselves.md) | `.workstation` files, how they're found, and the list of workstations |
| [0025](0025-a-starter-kit-that-never-overwrites.md) | The starter kit and its upgrades |
| [0026](0026-an-iro-ui-window-that-feels-native.md) | iro-ui's clean style, the header, the rows and Settings |
| [0027](0027-git-is-read-only-except-pull.md) | What the app does with Git |
| [0028](0028-runs-in-the-background.md) | The tray, starting with the system, one copy |
| [0029](0029-signed-updates-from-github.md) | Installers, releases and signed updates |
| [0030](0030-native-app-in-rust-on-rune.md) | A native app in Rust, on Rune, in two crates |
| [0031](0031-cleanup-only-moves-to-the-recycle-bin.md) | What Cleanup lists, and how it goes |
| [0032](0032-one-workstation-structure.md) | One structure for `.workstation` files, and what happens to any other |

0001 to 0021 described the Tauri versions, 0022 and 0023 an Electron one that was never released. What still held moved
into these; the originals are in Git history.

## Adding one

Write a record when a choice is costly to undo or easy to misread, not for a feature or a fix. Take the next number,
use the same headings, and keep it to one screen. When a choice changes, write a new record, add its row, and take the
replaced one out of the table and the folder in the same commit, so this folder only holds what's true now.
