# AGENTS.md — {{Title}}

Guide for AI agents working on {{Title}}, a Roblox game. This folder is the game's **home**: a plain folder, not a
git repo. Workspace rules: `games/AGENTS.md` and `games/roblox/AGENTS.md`.

## What this is

<!-- One paragraph: the pitch and who it's for. Owner and status live in `.workstation`. -->

- Started: {{Date}}
- Built with: Rojo (`game/default.project.json`)

## Map

| Folder | What | In git? |
|---|---|---|
| `game/` | The repo: a Rojo project (`default.project.json`, `src/`) and the place `{{Name}}.rbxl` it builds. Rules: `game/AGENTS.md` | yes (its own repo) |
| `docs/` | Design: pitch, systems, decisions | no |
| `assets/` | GFX and SFX sources, marketing art (`assets/README.md`) | no |
| `saves/` | Place snapshots, `YYYY-MM-DD_note.rbxl` | no |
| `_dump/` | What the game no longer uses, from `game/` too; the user empties it | no |

Add a row when you add a folder (a balancer in `tools/`, a site in `site/`, a `game/wiki/`…). One with its own rules
names them in its row: read them before editing there, since a session opened here doesn't load them by itself.

## Working here

- Open sessions here for design, asset or mixed work. For code, open them on `game/`: git features work there.
- New files from generators or MCP tools go to `assets/_inbox/` first.
- Before risky place edits, copy `game/{{Name}}.rbxl` to `saves/<date>_<note>.rbxl`.
- After uploading an asset, write its `rbxassetid` on the asset's card (`assets/.../asset.yaml`).
