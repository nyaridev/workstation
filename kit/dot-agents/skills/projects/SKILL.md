---
name: projects
description: Show what's in the workstation and check every project's .workstation file — projects without one or with a broken one, uncommitted or unpushed repos, stale sandbox folders. Use when the user asks what projects they have, wants an overview or status, or asks to check, refresh or clean up the registry.
argument-hint: "[category or filter]"
---

# Projects overview

1. **Run** `pwsh -NoProfile -File _meta/scripts/scan-projects.ps1`. Add `-Category <name>` to narrow it
   down, or `-Json` for structured output.
   Add `-GitStatus` for repository checks or `-Details` for instruction maps and sandbox ages. Unknown upstream counts remain unknown.
2. **Report briefly.** Start with the counts per category. Then list the problems:
   - **no .workstation**: project folders without one;
   - **invalid**: files that don't parse or miss a field;
   - repos with uncommitted changes or unpushed commits;
   - sandbox folders untouched for 60+ days;
   - **local map only** folders listed by a legacy wrapper. Preserve local instructions and report for review.
   - **not listed** folders: rules below a home or suite that its own agent files don't point to.
3. **Report only** for listings, searches and checks. Repair only the named scope when the user requests repairs.
   Preserve unknown fields, local findings and milestones. Report conflicts, unreadable files and uncertain ownership.
4. **Filters:** with a filter in `$ARGUMENTS` ("roblox", "partner", "in-development"), answer from the scan's
   `-Json` output (each project's tags, kind, status and owner) directly.
5. **Other folders:** to see what's in a folder outside the workstation, run `scan-projects.ps1 -Root <folder>`.
