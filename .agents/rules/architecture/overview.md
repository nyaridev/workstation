# Architecture overview

| Part | Owns | May use |
| --- | --- | --- |
| `crates/workstation-core/` | the logic: scanning, `.workstation` files, Git, settings, the kit, checking updates | no window: never iro-ui or Rune's drawing |
| `crates/workstation/` | the window, tray, start with the system, and when to check for updates | the core, iro-ui, Rune |
| `kit/` | the starter workstation, built into the program | nothing |

Cargo keeps the two crates apart: the core can't reach the window. In the window crate, each view is a folder
(`projects/`, `cleanup/`, `history/`, `milestones/`, `settings/`), `shell/` is what's around them, `system/` is the parts of the
operating system it touches, and `fake/` holds the made-up data that pictures and tests show.

## Where new things go

| New thing | Goes in |
| --- | --- |
| Anything that touches the disk or runs a program | `crates/workstation-core/`, with a test (`core.md`) |
| A kind of project or a place rule | `crates/workstation-core/src/scan/layout.rs` (`core.md`) |
| A view, a dialog, a row | its folder in `crates/workstation/src/` (`window.md`) |
| Something Cleanup can find | `crates/workstation-core/src/cleanup/rules.rs` (`core.md`) |
| A setting | `crates/workstation-core/src/settings.rs` and the Settings view (`window.md`) |
| A control (button, badge, field, dialog, icon) | an iro-ui component (`window.md`) |
| A file every new workstation gets | `kit/`, under its stored name (below) |

## The kit

- `kit/` is a generic workstation. Its files have neutral names so they don't act on this repo: a leading `.` becomes
  `dot-` (`dot-agents/`, `dot-gitignore`), and `AGENTS.md` becomes `AGENTS.kit.md`. Never read kit files as rules for
  this repo.
- `setup-kit.ps1` and `crates/workstation-core/src/kit.rs` write the same files: change both together.
- After reviewing a kit change, regenerate its manifest with `python -B scripts/check-kit.py --refresh`. Never make an
  upgrade overwrite a user's own files.
- Its instructions are `AGENTS.md` and `.agents/` only, so a workstation works with any agent. Global rule templates
  live in `_meta/templates/user-home/`.
- Nothing personal: no drive letters, user folders, real GitHub owners or private projects. Owners stay
  `<placeholders>`. A test in `kit.rs` catches the common cases.
- The `.workstation` format ships from `docs/workstation-file.md`; don't copy it into `kit/`.
