# ADR-0025: A starter kit that never overwrites

**Status:** Accepted
**Date:** 2026-12-25

## Context

People who download the app usually have no WORKSTATION yet. They should get the same layout, agent rules and templates
the author uses, without cloning anything. Later they change those files, and a newer kit must not undo that.

## Decision

- **`kit/` holds a generic workstation** that ships beside the app. "Set up a new one" and `setup-kit.ps1` write the
  same files, and only ones that don't exist yet. Links and existing project records stop the setup before it writes.
- **Its instructions work with any agent:** `AGENTS.md` routes, `.agents/rules/` guide a task, `.agents/skills/` hold
  procedures. Anything about one agent's settings stays with the user.
- **Files are stored under neutral names** (`dot-agents/`, `AGENTS.kit.md`), so they don't act on this repo.
- **Nothing personal:** no owner names, drive letters or private projects.
- **Upgrades are a separate, previewed step** (`sync-kit.py`, [guide](../../kit/_meta/docs/sync.md)). It adds missing
  files, updates a file only when a trusted manifest proves nobody changed it, and backs up the original first.
  Everything else is reported for the user to merge.

## Options considered

- **Download the kit at setup:** always the newest, but needs a network and a second thing to release.
- **Make the workstation itself a repo:** every project would sit inside one big repo, one `git add .` from being
  committed together.
- **Replace the files on upgrade:** simple, and loses the user's own rules.

## Consequences

- **Easier:** download, pick an empty folder, done.
- **Harder:** the kit is a generic copy of the author's own rules, kept in step by hand. `check-kit.py` and
  `test-kit.py` check it on every push; [the skill checks](../skill-checks.md) cover what they can't.
