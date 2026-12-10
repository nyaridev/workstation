# AGENTS.md — {{Title}}

Guide for AI agents working on {{Title}}. This folder is the game's **home**: a plain folder, not a git repo. The
game's repo is `game/`. Workspace rules: `games/CLAUDE.md`.

## What this is

<!-- One paragraph: the pitch and who it's for. Owner and status live in `.workstation`. -->

- Engine: {{Engine}}
- Started: {{Date}}

## Map

| Folder | What | In git? |
|---|---|---|
| `game/` | The game's repo | yes (its own repo) |
| `docs/` | Design and tech docs | no |
| `assets/` | Sources and working files (`assets/README.md`) | no |
| `_dump/` | What the game no longer uses, from `game/` too; the user empties it | no |
| `.claude/` | Claude Code settings for sessions started here (the guardrails come from the user settings) | no |

Add a row when you add a folder.

## Working here

- Code changes happen in `game/`. Follow `game/AGENTS.md` once it exists.
- Edit assets in `assets/`, never the game-ready copies in the repo.
- Record design decisions in `docs/` as they're made.
