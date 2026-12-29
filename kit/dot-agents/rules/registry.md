# .workstation files, the registry

Every project describes itself in a `.workstation` file in its main folder; the root's own file only marks the
workstation. The format doc, `_meta/docs/workstation-file.md`, has the fields, statuses, tags, where the file goes and
the plan's format: read it before writing or editing one. New files start from `_meta/templates/workstation-file/`.

## Keeping it current

- Listings and audits never write. Maintain the changed project's metadata with approved implementation work.
  Report unrelated problems separately. Never silently reconstruct an unreadable file or change an archive.
- In the approved scope, record the main repo's verified GitHub owner, `local` for a repo with no remote,
  or JSON `null` for a plain folder without a main repo. A planned publisher is separate. Check visibility
  (`gh repo view <owner>/<repo> --json visibility` for GitHub). Only a verified public repo gets `public`.
  If ownership or visibility is uncertain, preserve existing values, flag the gap and avoid guessing.
- Apply `workstation-file` with `-Merge` only for a missing record. Preserve other fields, notes and plans.
  Validate with `pwsh -NoProfile -File _meta/scripts/scan-projects.ps1 -Details -Json` from the workstation root.
  Check the expected path in `Projects` and resolve relevant `Invalid`, `NoFile`, `Unlisted` and `LocalOnly`
  findings within scope. Report `Skipped` paths and gaps outside scope without editing them.
- **It's committed, so it may be public:** `notes` never name paths on this machine (`AGENTS.md` → Paths).
- **A mod or emulator home's** `notes` lists its mods or emulators.
- **Tags:** reuse ones already in use before inventing new ones. Partner games get `partner`, client work `client`.

## Plans

A project's plan is in its `tracks`, kept by agents and read by the user in the Workstation app. Write the whole
structure at once: first the tracks, then each track's milestones, then the steps of the bigger ones.

- **Add one** only from a plan the user agreed to: their own list, or steps you proposed and they accepted. Most
  projects have none.
- **A track** is one line of work with an order of its own ("Server", "Rewrite"), with a sentence on what it covers and
  its own number prefix (`M1`, `R1`). One plan is one track.
- **Split a milestone that takes more than a sitting** into `steps` (`M2a`, `M2b` under `M2 …`). Never list its parts as
  milestones of their own.
- **Mark a milestone or step done** in the same task that finishes it, never earlier: `done: true` means finished and
  checked. A milestone with steps has no `done`.
- **Change the plan** (add, drop, reorder or rename) only when the user agrees. Keep each `description` to one short
  line.
- A project that also keeps a milestone table in `docs/adr/README.md` (the `architect` and `reverse-engineer` skills)
  keeps both in step: same names, same order, done at the same time.

## One structure

The app and `scan-projects.ps1` accept only the documented structure. Any other field, an older form too, makes the
project show "Config incorrect" without its plan. Check a file you changed with `scan-projects.ps1 -Json`: its path must
not be in `Invalid`. Turning an old plan into tracks is a change to the plan: ask first.
