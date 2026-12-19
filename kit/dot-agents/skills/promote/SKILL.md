---
name: promote
description: Turn an existing idea, sandbox experiment or verified fork into an active workstation project, or restore an archived project. Preserve original material and history. Use move-project for relocation alone.
---

# Promote or restore a project

## Plan one transition

Use `$ARGUMENTS`, `/where` and `_meta/docs/where-things-go.md` to identify the source, destination,
engine or category and any existing work. Read the workstation and direct category instructions.
For relocation alone use `/move-project`. If the destination already contains the intended project,
check for a previous partial run before proposing further work.

Follow **Moving** in `.agents/rules/safety.md`, including the Git and collision checks. Show the planned
path, retained material, additions, metadata and any remote changes. Confirm unsettled decisions together.
An approval for a local move never authorizes a remote write. Plan for each applicable case *before*
the transfer, then transfer once and verify before adapting the destination.

## Apply the selected case

- **Game idea to game home.** Resolve the engine. Keep the complete design, scripts, assets and local
  findings together as the home. If the idea is itself a repo, resolve the history and nesting plan first.
  Use only missing engine and home templates from the `new-project` recipe. Preview `game-home` and any
  matching overlay with `-Merge`. Reuse an existing `game/` repo or create it once. Update an existing
  design status only when the format and the agreed stage support it.
- **Other idea or sandbox experiment.** Preserve the entire folder, including hidden files and any history.
  Keep the original README unless a reviewed, collision-free rename to `docs/idea.md` is needed.
  Apply only missing category files. Never run a fresh-project generator over the source. Use a separate
  scratch scaffold for comparison if needed. Initialize Git only for a required, missing repository.
- **External fork to owned project.** Verify the user's fork exists, ownership, upstream identity,
  license and any redistribution conditions. If no fork exists, pause that conversion. Inspect all fetch
  and push URLs and branch tracking. Preserve unrelated remotes. Reuse a correct `origin` for the fork
  and `upstream` for the original. Only rename or add proven mappings within the agreed plan. Stop for
  conflicting names or destinations. Never push to the original. Check tracking again. Keep private
  metadata local until reviewed. For an owned, shareable record remove only its specific local exclusion,
  preserving other entries. Never force-add an ignored file.
- **Archive to active.** Remove exactly the leading `archive/` from the relative path. Verify the destination
  is still correct and available. Restore the complete project including its records. Make any approved
  updates only in the active location. Keep existing status unless the agreed stage changed. Report any
  hosting archive, transfer or owner mismatch. Restoring locally does not change hosting.

## Verify

Use only the relevant registration and check steps from `/new-project`. Reconcile kind, stack, status
and verified ownership in place. Preserve notes, unknown keys and milestone history. Update scoped path
references and instruction maps. Follow `.agents/rules/registry.md` and verify the resulting location,
Git history, remotes, tracking, expected changes and applicable project checks. Report retained copies,
unresolved conflicts and incomplete work.
