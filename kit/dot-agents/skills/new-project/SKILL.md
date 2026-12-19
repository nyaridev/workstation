---
name: new-project
description: Create and register a new workstation project, saved idea, asset or experiment. Use for explicit creation and scaffolding requests. Route existing work to clone-project, move-project or promote and placement questions to where.
---

# Create a project

## Plan the destination

1. Read the workstation `AGENTS.md`, `_meta/docs/where-things-go.md` and the direct category and engine
   instructions. Use `$ARGUMENTS` and the conversation. For brainstorming or placement alone, stay read-only.
2. Resolve a title, kebab-case slug, kind, stack and target. Use `/where` to check for duplicates, including
   archives and unregistered items. For a likely match, offer to continue, restore, move or promote it.
   Check the actual path and parent repository before writing. Reject links, overlaps and unexpected content.
3. Read just the matching recipe below. Show the home, repository roots, proposed publisher from the
   owners table if relevant, template or generator, downloads, local Git work and missing prerequisites.
   Confirm the plan once if not already approved. Separate any remote creation and push decisions.
   Keep the default local. Never use a placeholder owner as an account.

## Scaffold only the missing parts

| Kind | Recipe |
|---|---|
| Roblox game | `types/roblox.md` |
| Godot game | `types/godot.md` |
| Game in another engine | `types/game-other.md` |
| Web, desktop or bot app | `types/app.md` |
| Tool, script or plugin | `types/tool.md` |
| Framework or suite | `types/framework.md` |
| Mod | `types/mod.md` |
| Server emulator | `types/emulator.md` |
| Asset set, pack or brand kit | `types/asset.md` |
| Research study | `types/research.md` |
| Idea | `types/idea.md` |
| Sandbox experiment | `types/sandbox.md` |

Run recipe template commands from the workstation root. For example, preview a new tool with

```powershell
pwsh -NoProfile -File _meta/scripts/new-from-template.ps1 -Template repo-base,tool-python -Destination tools/demo -Name demo -Title "Demo" -DryRun
```

Read `_meta/templates/README.md` and the script header for available options. Preview each destination.
Later templates take precedence within a batch. Use `-Merge` only for agreed additions to an existing
folder. Check skipped paths and reconcile conflicts explicitly. Run the reviewed plan without `-DryRun`.
Review tool versions, sources, install hooks and scripts before authorized execution. Use the existing
toolchain where possible. If a step fails, keep partial results, report the boundary and retry only the
missing work. Never restart a generator over user files.

## Register and check

1. Inspect what the generator actually created, including Git roots and commits. Initialize only a required,
   missing repo at its planned root. Keep homes and suites plain. For ideas, research, packs and experiments,
   only initialize Git when requested.
2. Fill in known prompts and follow `.agents/rules/instructions.md`. Update the home or suite map after
   setup, including nested instruction folders. Preserve existing rules and private findings.
3. Follow `.agents/rules/registry.md` once per record. Games, mods and emulators use the home. A suite
   and each member have separate records. Register `tools/scripts/` once. Skip individual scripts,
   sandbox experiments, library sets and brands. Run the registry check for all affected records.
4. Run the recipe's relevant checks. Follow `.agents/rules/git-github.md` and repository policy.
   Review ignores, exact paths, staged changes and ownership. Exclude secrets, heavy sources and unrelated
   work. Make at most one authorized scaffold commit per repo, including eligible metadata. Respect
   existing history and any recipe subject for a setup commit on top of it.

Report what exists, the verified checks, gaps and next steps. If publishing was explicitly approved,
verify destination and visibility, reconcile metadata before pushing and check the result. Offer to
continue in the project folder (the home for games) without starting another session.
