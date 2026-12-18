# ADR-0020: The kit's instructions work with any agent

**Status:** Accepted
**Date:** 2026-12-18
**Changes:** ADR-0003 (the kit's `CLAUDE.md` files, `.claude/` rules and skills)

## Context

The kit shipped its rules as `CLAUDE.md` files and `.claude/` folders, which only Claude Code reads. People set up a
workstation with other agents too, and Claude Code now reads `AGENTS.md` by itself.

## Decision

- **`AGENTS.md` and `.agents/` only,** in the kit, in the projects its templates make, and in this repo. `.claude/`
  keeps what Claude Code reads nowhere else (`launch.json` here).
- **Each `AGENTS.md` lists what to read and when,** because no agent loads `.agents/rules/` or `.agents/knowledge/` by
  itself.
- **`.agents/knowledge/`** holds facts and how-tos about an engine. The Roblox and Godot engine templates ship with some.
- **`.configs/`** holds tool configs every project on a machine shares, starting with Cargo's build folder.
- **The kit's README connects a machine** (global rules, skills, settings, Cargo) with commands for Windows and for
  macOS and Linux. The app doesn't run them: it writes only inside a workstation.

## Options considered

- **Ship both `CLAUDE.md` and `AGENTS.md`:** works in older Claude Code versions, but every rule has two places to drift.
- **Let the app connect the machine:** one click, but it would write to the user's home folder, which
  `overview.md` rules out.

## Consequences

- **Easier:** the same workstation works in Claude Code, Codex and others.
- **Harder:** a rule no table lists is never read. Claude Code needs 2.1.277 or newer, and the kit's user settings
  wherever a project still has a `CLAUDE.md`.
- **Workstations set up before this** keep their files: setup never overwrites. Setting up the same folder again adds the
  new files beside the old ones, so move the old rules over by hand.
- **Rules:** `.agents/rules/architecture/overview.md` → The kit.
