---
name: archive-project
description: Archive a specified workstation project locally, preserving its layout and history. Use only for explicit archival intent. Hosting changes require their own approval. Use promote to restore an archive.
---

# Archive a project

## Establish scope

Read the workstation and `archive/AGENTS.md` instructions. A finished task or a status update alone
needs no move. Resolve `$ARGUMENTS` with `/where`. For an existing archive, report its path and stop.
For restoration use `/promote`. Check the actual project unit, including all repositories and metadata.
Do not archive an entire suite, home or shared repository when the user named just one component.

Apply **Moving** in `.agents/rules/safety.md` and `.agents/rules/git-github.md`. Confirm the exact
`<relative-path>` to `archive/<relative-path>` transition and any pending work unless already covered.
A target collision, incomplete inventory or unclear ownership needs resolution before any related writes.
Validate the active record first. Keep status and milestones intact unless an explicit change is approved.
Archival is determined by the path.

## Optional hosting changes

Default to local archival only. A request to archive on the hosting service alone leaves the folder
in place. For each explicitly approved hosting operation verify the account, exact repository identity,
ownership, access and intended effect. Exclude partners and upstream references from ownership changes.

- **Read-only hosting.** For GitHub use `gh repo archive <owner>/<repo>` only for that choice and verify
  the resulting archived state.
- **Transfer.** Verify the chosen archive organization from the owners table, permissions, destination
  availability and any effects on collaborators. Never substitute a placeholder. For an approved GitHub
  transfer use `gh api -X POST repos/<owner>/<repo>/transfer -f new_owner=<archive-org>`. Verify the
  same repository identity under its new owner and check visibility. An accepted request or redirect
  alone is insufficient. While pending, preserve local remotes and metadata. Report the pending decision
  and defer any dependent step. Do not retry a submitted transfer blindly.

After a confirmed transfer update only the verified affected remote URLs, preserving transport, separate
push destinations and unrelated remotes. Reconcile the active record under `.agents/rules/registry.md`.
Recheck tracking, changes and the transfer baseline before moving. Report partial success separately for
each repository. Never edit a read-only archive to finish a pending transfer.

## Verify the local archive

For an approved local archive, use the shared transfer and verification procedure once. Preserve all
relative paths, instructions, records and local findings. Verify the archived entry with
`pwsh -NoProfile -File _meta/scripts/scan-projects.ps1 -Category archive -Json` and confirm the expected
active location is absent after a rename. If both copies remain, report the incomplete transition. Keep
the archive read-only. Report the verified local and hosting states separately.
