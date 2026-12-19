---
name: move-project
description: Import an existing project from another location or refile one within a workstation. Preserve the source on imports and verify every repository. Use promote for conversion or restoration and archive-project for retirement.
---

# Import or refile a project

## Plan

Read the workstation `AGENTS.md`, `_meta/docs/where-things-go.md` and applicable source and destination
instructions. Identify the actual project unit from `$ARGUMENTS` and `/where`. Distinguish a home from
an individual repository. Include related sources, saves, instructions, records and local knowledge.
For an ambiguous match, resolve the identity first. Use `/promote` for a change of purpose or restoration.

Follow **Moving** in `.agents/rules/safety.md` for preflight, approval, transfer method and verification.
Map each piece once to its final path. Preserve a whole home's structure. A standalone game repo goes
in `game/` under a new home, with source art in `assets/` and separate saves in `saves/`. Reserve only
the new parent if needed. Add missing home files *after* verifying the transfer.

## Copy procedure

Use only when the shared rule calls for a copy. Copy into a new destination. Include hidden files and
Git history. On Windows substitute the verified paths and run

```powershell
robocopy "<src>" "<dst>" /E /XJ /SL /XC /XN /XO /COPY:DAT /DCOPY:DAT /R:1 /W:1
```

Use `/XD` only for individually approved, reproducible exclusions. Capture `$LASTEXITCODE` immediately.
Codes 8 or higher indicate failure. Investigate extras, mismatches and unexpected skips even below 8.
Elsewhere use a non-overwriting copy that preserves required metadata without following links.
Never mirror, purge or remove the source. Run the shared verification before modifying anything.

## Complete the move

1. Preserve existing project files. Use the matching `new-project` home templates with a preview and
   `-Merge` only for missing files. Do not initialize Git over existing work. Reconcile overlapping
   instructions with the user and retain local findings. Do not generate a second engine project.
2. Search approved text files for the former path using both slash styles. Check maps, configs,
   scripts and launchers. Use relative paths or command names in shared repos. Report references outside
   scope. Review changes before any authorized commit. Rebuild excluded outputs only when authorized.
3. Follow `.agents/rules/instructions.md` and `.agents/rules/registry.md`. Update affected maps and records
   in scope, preserve extra keys, and use only a safe name for provenance. Verify the destination is
   discoverable, compare final Git changes with the approved edits and report residual references,
   omissions and retained copies. Leave the user in control of every original.
