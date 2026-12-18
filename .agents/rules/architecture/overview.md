# Architecture overview

Rust does every disk read and write; React only shows what Rust sends it and calls commands. A workstation is a root
folder the app remembers, marked by its `.workstation`; each project in it has its own `.workstation` file
(`docs/workstation-file.md`, ADR-0019). Reasons: `docs/adr/`.

## Modules

| Module                                | Owns                                                  | May depend on              |
| ------------------------------------- | ----------------------------------------------------- | -------------------------- |
| `src-tauri/src/workstations.rs`       | the user's list of workstations                       | nothing in the app         |
| `src-tauri/src/scan/`                 | finding projects, reading and writing their `.workstation`, when each was last edited | nothing in the app |
| `src-tauri/src/git.rs`                | running `git` for status                              | nothing in the app         |
| `src-tauri/src/kit.rs`                | copying the embedded starter kit                      | nothing in the app         |
| `src-tauri/src/update.rs`             | the app's own updates from GitHub releases (ADR-0014) | `settings.rs`, `tauri`     |
| `src-tauri/src/settings.rs`           | the app's settings and each workstation's saved list filters (`settings.json`, ADR-0009) | nothing in the app |
| `src-tauri/src/window.rs`             | building the main window with its frame               | `settings.rs`, `tauri`     |
| `src-tauri/src/tray.rs`, `start.rs`   | the tray and closing; the start entry (ADR-0015)      | `settings.rs`, `tauri`     |
| `src-tauri/src/watch.rs`              | the watcher and `projects-changed`                    | `scan/`, `tauri`           |
| `src-tauri/src/commands.rs`, `lib.rs` | the Tauri surface                                     | the modules above, `tauri` |
| `src/lib/`                            | every `invoke` and `listen`, fake data outside Tauri  | `@tauri-apps/*`            |
| `src/app/`                            | the header, views list, backdrop and settings context | `src/lib/`, `iro-ui`       |
| `src/features/<view>/`                | one view each                                         | `src/lib/`, `iro-ui`       |

## Where new things go

| New thing                                        | Goes in                                                    |
| ------------------------------------------------ | ---------------------------------------------------------- |
| Anything that touches the disk or runs a program | a Rust logic module, exposed by a command (`backend.md`)   |
| A kind of project or a place rule                | a row in `src-tauri/src/scan/layout.rs` (`backend.md`)     |
| A command the window calls                       | `commands.rs`, over a logic module (`backend.md`)          |
| A view (tab or header button)                    | `src/features/<view>/`, listed in `src/app/views.ts` (`frontend.md`) |
| A setting                                        | `src-tauri/src/settings.rs` and the Settings view (`frontend.md`) |
| A control (button, badge, field, dialog, icon)   | an iro-ui component and `iro-ui/icons` (`frontend.md`)     |
| Shared UI pieces built from iro-ui               | `src/components/` once two views need them                 |
| Layout and app-only looks                        | `src/styles.css` or the view's `.css`, `--iro-*` tokens only |
| Types shared with Rust                           | `src/lib/types.ts`, matching the Rust struct's serde names |
| A file every new workstation gets                | `kit/`, under its stored name (below)                      |

## The kit

- `kit/` is a generic workstation, built into the exe by `src-tauri/src/kit.rs`. Store its files under neutral names so
  they don't act on this repo: a leading `.` becomes `dot-` (`dot-agents/`, `dot-gitignore`), and `AGENTS.md` becomes
  `AGENTS.kit.md`. Never read kit files as rules for this repo.
- The kit's instructions are `AGENTS.md` and `.agents/` only, so a workstation works with any agent (ADR-0020). What one
  harness needs goes in `_meta/templates/user-home/`, and the README's Set up a machine says how to connect it, with
  commands for Windows and for macOS and Linux.
- Nothing personal in the kit: no drive letters, user folders, real GitHub owners or private projects. Owners stay
  `<placeholders>`. `kit.rs`'s `the_kit_is_safe_to_ship` test checks the common cases.
- The `.workstation` format ships from `docs/workstation-file.md` (as `_meta/docs/workstation-file.md`); don't copy
  it into `kit/`.

## Rules

- Never delete, move or rename anything inside a workstation. The only writes are adding or editing a project's
  `.workstation`, copying kit files that don't exist yet, and `git pull --ff-only` in a repo when the user clicks Pull
  (ADR-0018).
- The only network calls are the updater's, to this app's own GitHub releases (ADR-0014), and git's own during a pull
  the user asked for. No other HTTP client, no telemetry, nothing fetched on a timer.
- No paths to anyone's PC in code, config, tests or docs. Tests build fake workstations in a temp folder.
- Only `src/lib/backend.ts` imports `@tauri-apps/*`; the window is iro-ui in the sumi style and works like Scrappy's
  (ADR-0008, ADR-0010). Details: `frontend.md`.
- Builds, installers, workflows and the updater's keys follow `release.md` (ADR-0016).
- Architecture changes need a new ADR in `docs/adr/`, plus an update to `docs/adr/README.md` and these rules.
