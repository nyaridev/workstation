---
name: projects
description: List workstation projects, filter the registry, check Git status or audit project records and instruction maps. Listings are read-only. Use for inventory and project health, not individual placement questions.
---

# Project inventory

Run `pwsh -NoProfile -File _meta/scripts/scan-projects.ps1 -Json` from the workstation root.
Use the narrowest applicable mode. Add `-Category <folder>` for a known category. A tag, engine,
owner or status is a result filter, not a category. Include the archive separately if relevant.

| Request | Options | Coverage |
|---|---|---|
| List, search or count | Default | Registry fields and missing or invalid metadata |
| Working tree or unpushed work | `-GitStatus` | Local Git status of direct repos and discovered nested repos |
| Instruction maps and sandbox ages | `-Details` | Local-only and missing map entries, nested paths and age |
| Comprehensive audit | `-GitStatus -Details` | All the above, subject to scope and recorded gaps |
| Explicit outside inventory | `-Root <folder>` | Repository locations only, at most five levels below that root |

- Read `Projects` for locations and `Repositories` for Git results. Count each repository once.
  A home can contain multiple repos. Nested discovery stops at a repository boundary and searches
  up to three levels below a non-repo home. Skipped dependencies and links are outside coverage.
- Use paths to filter engines. Compare tag tokens, owner and status as whole values. Separate archived
  records, unregistered folders, untracked experiments and invalid metadata from active project counts.
- Summarize the requested result first. Report unavailable checks and relevant `Skipped` entries.
  Unknown upstream, unavailable status and unrequested checks are never evidence of a clean repo.
  Compare against local tracking refs only. No fetch. Distinguish stale experiments, `LocalOnly` and
  `Unlisted`. Preserve local maps and knowledge.
- Listings and audits never repair. For explicit repairs, follow `.agents/rules/registry.md`, preview
  the exact targets and preserve unknown fields, milestones and edits. Skip unreadable or ambiguous
  records until resolved. Respect archive restrictions. Recheck only the affected scope.
