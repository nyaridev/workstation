# ADR-0020: The kit's instructions work with any agent

**Status:** Accepted
**Date:** 2026-12-18
## Context

The earlier project instructions relied on a particular runtime. Other tools could miss parent rules.

## Decision

Use `AGENTS.md` for routing, `.agents/rules/` for task-specific guidance, and `.agents/skills/` for procedures.
Keep setup and permissions in user-controlled configuration. Load all relevant parents explicitly.
Use `.configs/` for shared tool configuration. Keep existing projects intact during upgrades.

## Options considered and consequences

Duplicated instruction trees drift. Shared Markdown needs explicit routing and a check for missing references.
Existing installations require review before migration.
