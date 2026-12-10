# .workstation files, the registry

Every project describes itself in a `.workstation` file in its main folder; the root's own file only marks the
workstation. The format doc, `_meta/docs/workstation-file.md`, has the fields, statuses, tags, where the file goes and
the milestone format: read it before writing or editing one. New files start from `_meta/templates/workstation-file/`.

## Keeping it current

- **Update it without asking,** in any session, even one opened on a project folder: write, fix or update a
  project's `.workstation` in the same task as the change, then say what changed in one line. Never delete one.
- **It matches reality.** When a file disagrees with the disk or GitHub, fix the file: `owner` is the main repo's
  GitHub owner (`local` with no remote), and the `public` tag is there exactly when that repo is public
  (`gh repo view <owner>/<repo> --json visibility`). Fix a mismatch in the same task that causes or notices it.
- **It's committed, so it may be public:** `notes` never name paths on this machine (`AGENTS.md` → Paths).
- **A mod or emulator home's** `notes` lists its mods or emulators.
- **Tags:** reuse ones already in use before inventing new ones. Partner games get `partner`, client work `client`.
- `pwsh -NoProfile -File _meta/scripts/scan-projects.ps1` checks every file. Fix each "invalid" or "no .workstation"
  line it reports.

## Milestones

Milestones are the project's plan, kept by agents and read by the user in the Workstation app.

- **Add them** only from a plan the user agreed to: their own list, or steps you proposed and they accepted. Most
  projects have none.
- **Mark one done** in the same task that finishes it, never earlier: `done: true` means finished and checked.
- **Change the plan** (add, drop, reorder or rename) only when the user agrees. Keep each `description` to one short
  line.
- **Several plans at once** (a server and a rewrite) are separate tracks, each with its own number prefix (`M1`, `R1`).
- A project that also keeps a milestone table in `docs/adr/README.md` (the `architect` and `reverse-engineer` skills)
  keeps both in step: same names, same order, done at the same time.
