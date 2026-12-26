# .workstation files, the registry

Every project describes itself in a `.workstation` file in its main folder; the root's own file only marks the
workstation. The format doc, `_meta/docs/workstation-file.md`, has the fields, statuses, tags, where the file goes and
the milestone format: read it before writing or editing one. New files start from `_meta/templates/workstation-file/`.

## Keeping it current

- Listings and audits never write. Maintain the changed project's metadata with approved implementation work.
  Report unrelated problems separately. Never silently reconstruct an unreadable file or change an archive.
- In the approved scope, record the main repo's verified GitHub owner, `local` for a repo with no remote,
  or JSON `null` for a plain folder without a main repo. A planned publisher is separate. Check visibility
  (`gh repo view <owner>/<repo> --json visibility` for GitHub). Only a verified public repo gets `public`.
  If ownership or visibility is uncertain, preserve existing values, flag the gap and avoid guessing.
- Apply `workstation-file` with `-Merge` only for a missing record. Preserve other fields, notes and milestones.
  Validate with `pwsh -NoProfile -File _meta/scripts/scan-projects.ps1 -Details -Json` from the workstation root.
  Check the expected path in `Projects` and resolve relevant `Invalid`, `NoFile`, `Unlisted` and `LocalOnly`
  findings within scope. Report `Skipped` paths and gaps outside scope without editing them.
- **It's committed, so it may be public:** `notes` never name paths on this machine (`AGENTS.md` → Paths).
- **A mod or emulator home's** `notes` lists its mods or emulators.
- **Tags:** reuse ones already in use before inventing new ones. Partner games get `partner`, client work `client`.

## Milestones

Milestones are the project's plan, kept by agents and read by the user in the Workstation app.

- **Add them** only from a plan the user agreed to: their own list, or steps you proposed and they accepted. Most
  projects have none.
- **Mark one done** in the same task that finishes it, never earlier: `done: true` means finished and checked.
- **Change the plan** (add, drop, reorder or rename) only when the user agrees. Keep each `description` to one short
  line.
- **Split a big milestone** into `steps` (`M2a`, `M2b` under `M2`) instead of listing its parts as milestones. Set the
  milestone's own `done` with its last step.
- **Several plans at once** (a server and a rewrite) are separate tracks, each with its own number prefix (`M1`, `R1`).
- A project that also keeps a milestone table in `docs/adr/README.md` (the `architect` and `reverse-engineer` skills)
  keeps both in step: same names, same order, done at the same time.
