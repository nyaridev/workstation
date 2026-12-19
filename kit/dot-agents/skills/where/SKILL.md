---
name: where
description: Find an existing workstation project or asset, check for duplicates or recommend a destination. Use for placement and lookup questions without creating or changing files.
---

# Find a project or choose a home

Work read-only. Resolve paths from the workstation root. Read `_meta/docs/where-things-go.md` and the
applicable category rules. Respect the user's search boundary and avoid linked or private destinations.

1. For a lookup or proposed new project, use `pwsh -NoProfile -File _meta/scripts/scan-projects.ps1 -Json`.
   Use the unfiltered registry when checking for previous work across categories and archives. For an
   unregistered item like a library asset or one-file script, inspect its expected parent directly.
2. Rank evidence. A verified path or matching repository identity is strongest. Next compare normalized
   titles and slugs, then descriptions, tags and related terms. Keep owner, engine, status and category
   visible when they distinguish projects. Similar words suggest candidates, never a confirmed duplicate.
3. Lead with the strongest result. Label archived matches and mention restoration only when relevant.
   With several plausible matches, show the distinguishing fact and ask only if a decision is needed.
   State search gaps such as invalid records or inaccessible paths. Never claim absence beyond coverage.
4. For placement, give a root-relative path and the rule that determines it. Distinguish a home from
   its nested repository. Offer creation only for a new item, and promotion or moving only when appropriate.
   For a pure lookup, stop with the answer.
