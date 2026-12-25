# Architecture overview

| Part | Owns | May use |
| --- | --- | --- |
| `electron/core/` | the logic: scanning, `.workstation` files, Git, settings, the kit, checking updates | Node, `shared/` |
| `electron/main/` | the window, tray, start with the system, updates, and answering the window's commands | Electron, `core/`, `shared/` |
| `electron/preload/` | the bridge between the two | Electron, `shared/` |
| `shared/` | the types both sides use, and the list of commands (`contract.ts`) | nothing |
| `src/app/` | the header, views list, notices, and the settings and workstation state | iro-ui, `shared/`, `src/lib/` |
| `src/features/<view>/` | one view each | the same, and `src/app/`'s contexts |
| `src/lib/` | talking to the main process, and the fake data for the browser | `shared/` |
| `kit/` | the starter workstation | nothing |

`scripts/check-boundaries.mjs` checks the imports.

## Where new things go

| New thing | Goes in |
| --- | --- |
| Anything that touches the disk or runs a program | `electron/core/`, with a test, then a command (`backend.md`) |
| A kind of project or a place rule | `electron/core/scan/layout.ts` (`backend.md`) |
| A view (tab or header button) | `src/features/<view>/`, listed in `src/app/views.ts` (`frontend.md`) |
| A setting | `electron/core/settings.ts` and the Settings view (`frontend.md`) |
| A control (button, badge, field, dialog, icon) | an iro-ui component and `iro-ui/icons` (`frontend.md`) |
| Shared UI pieces built from iro-ui | `src/components/`, once two views need them |
| A file every new workstation gets | `kit/`, under its stored name (below) |

## The kit

- `kit/` is a generic workstation, shipped beside the app. Its files have neutral names so they don't act on this repo:
  a leading `.` becomes `dot-` (`dot-agents/`, `dot-gitignore`), and `AGENTS.md` becomes `AGENTS.kit.md`. Never read kit
  files as rules for this repo.
- `setup-kit.ps1` and `electron/core/kit.ts` write the same files: change both together.
- After reviewing a kit change, regenerate its manifest with `python -B scripts/check-kit.py --refresh`. Never make an
  upgrade overwrite a user's own files.
- Its instructions are `AGENTS.md` and `.agents/` only, so a workstation works with any agent. Global rule templates
  live in `_meta/templates/user-home/`.
- Nothing personal: no drive letters, user folders, real GitHub owners or private projects. Owners stay
  `<placeholders>`. A test in `kit.test.ts` catches the common cases.
- The `.workstation` format ships from `docs/workstation-file.md`; don't copy it into `kit/`.

## Rules

- The app never deletes, moves or overwrites anything in a workstation. Its only writes there: adding or editing a
  project's `.workstation`, kit files that don't exist yet, and `git pull --ff-only` when the user clicks Pull.
- The only network calls are the updater's, to this app's own GitHub releases, and git's own during a pull the user
  asked for. No telemetry.
- It works on Windows, macOS and Linux; CI checks all three.
- No paths to anyone's PC in code, config, tests or docs. Tests build fake workstations in a temp folder.
- A choice that's costly to change gets a record in `docs/adr/`; that folder's README says how. Update these rules in the
  same task.
