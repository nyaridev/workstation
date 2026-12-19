# Architecture overview

Rust does every disk read and write; React only shows what Rust sends it and calls commands. A workstation is a root
folder the app remembers, marked by its `.workstation`; each project in it has its own `.workstation` file
(`docs/workstation-file.md`, ADR-0019). Reasons: `docs/adr/`.

What each module owns and may depend on: `docs/adr/README.md` → Modules.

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
  `AGENTS.kit.md`. Never read kit files as rules for this repo. See ADR-0021 for upgrades.
- The kit's instructions are `AGENTS.md` and `.agents/` only, so a workstation works with any agent (ADR-0020). What one
  harness needs goes in `_meta/templates/user-home/`, and the README's Set up a machine says how to connect it, without publishing runtime settings.
- Nothing personal in the kit: no drive letters, user folders, real GitHub owners or private projects. Owners stay
  `<placeholders>`. `kit.rs`'s `the_kit_is_safe_to_ship` test checks the common cases.
- The `.workstation` format ships from `docs/workstation-file.md` (as `_meta/docs/workstation-file.md`); don't copy
  it into `kit/`.

## Rules

- Never delete, move or rename anything inside a workstation. The only writes are adding or editing a project's
  `.workstation`, copying kit files that don't exist yet, and `git pull --ff-only` in a repo when the user clicks Pull
  (ADR-0018).
- The only network calls are the updater's, to this app's own GitHub releases (ADR-0014), and git's own during a pull
  the user asked for. No other HTTP client, no telemetry. The optional update check runs at startup and every six hours.
- No paths to anyone's PC in code, config, tests or docs. Tests build fake workstations in a temp folder.
- Architecture changes need a new ADR in `docs/adr/`, plus an update to `docs/adr/README.md` and these rules.
