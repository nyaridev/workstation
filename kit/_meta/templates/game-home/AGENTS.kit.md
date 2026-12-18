# AGENTS.md — {{Title}}

Guide for AI agents working on {{Title}}. This folder is the game's **home**: a plain folder, not a git repo. The
game's repo is `game/`. Workspace rules: `games/AGENTS.md`.

## What this is

<!-- One paragraph: the pitch and who it's for. Owner and status live in `.workstation`. -->

- Engine: {{Engine}}
- Started: {{Date}}

## Map

| Folder | What | In git? |
|---|---|---|
| `game/` | The game's repo. Rules: `game/AGENTS.md` | yes (its own repo) |
| `docs/` | Design and tech docs | no |
| `assets/` | Sources and working files (`assets/README.md`) | no |
| `_dump/` | What the game no longer uses, from `game/` too; the user empties it | no |

Add a row when you add a folder. One with its own rules names them in its row: read them before editing there, since a
session opened here doesn't load them by itself.

## Working here

- Open sessions here for design, asset or mixed work. For code, open them on `game/`, or on `game/<folder>/` when it has
  its own rules: git features work there.
- New files from generators or MCP tools go to `assets/_inbox/` first.
- Edit assets in `assets/`, never the game-ready copies in the repo.
- Record design decisions in `docs/` as they're made.
