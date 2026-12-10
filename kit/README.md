# WORKSTATION

- This folder is your home for every project: games, mods, apps, tools, frameworks, assets, ideas and research.
- Open Claude Code here and say what you want; one of seven skills puts it in the right place.
- Every project has a fixed home by what it is, so anything can be found again by kind.
- Nothing gets deleted, and nothing reaches GitHub without your yes; new repos are always private.
- The layout and rules are a starting point: when you work differently, Claude updates the rule.

## Example: a new Roblox game

You say "New Roblox game called Fish Dive". `/new-project` then:

1. Searches every project's `.workstation` for the same game under another name (`fish`, `dive`, `diving`), and offers
   to continue a match instead.
2. Shows one plan to confirm: `games/roblox/fish-dive/`, the owner from your `AGENTS.md`, and what gets created.
3. Makes `games/roblox/` with its rules, since this is your first Roblox game.
4. Writes the game home: `AGENTS.md`, `CLAUDE.md`, `docs/`, `assets/`, `saves/` and `_dump/`.
5. Makes `game/` a Rojo project, builds the place `fish-dive.rbxl` and commits it.
6. Registers the game in `fish-dive/.workstation`, and asks before creating a private GitHub repo.

## First steps

1. Fill in the GitHub owners table in `AGENTS.md` (Names and owners) with your own account and orgs, and delete the
   rows you don't need. `gh api user --jq .login` shows your GitHub username.
2. Delete the categories you won't use, and set your own stacks (Make it yours, below).
3. Put `_toolchains/bin/` on your PATH if you'll use the shims there (`_toolchains/README.md`).
4. Tell Claude Code about this folder in every session, not only the ones opened here:
   1. Copy `_meta/templates/user-claude/WORKSTATION.md` to `~/.claude/WORKSTATION.md`, and replace every
      `<workstation>` in it with this folder's path.
   2. Add the line `@WORKSTATION.md` to `~/.claude/CLAUDE.md` (create the file if it doesn't exist).
   3. Merge `_meta/templates/user-claude/settings.json` into `~/.claude/settings.json`: the guardrails (ask before a
      push or a delete, never `git clean`…), auto memory off and no AI attribution in commits.
5. Open the Workstation app and add this folder, or keep using it with Claude Code alone.

## Make it yours

- **Folders:** keep the categories you use, delete the rest, and add your own. A new category gets a `CLAUDE.md` with
  its rules and a row in the `AGENTS.md` map.
- **Stacks and engines are defaults:** the app stack in `apps/CLAUDE.md`, the Python shape in `tools/CLAUDE.md`, and
  the Roblox and Godot recipes in `/new-project`. Swap in the tools you use.
- **Engines are made as you go:** `games/` starts empty, and your first game in an engine creates `games/<engine>/`
  with its own rules.

## What to say

| Say | Skill |
|---|---|
| "New Roblox game called Fish Dive" | `/new-project` |
| "Clone https://github.com/…" | `/clone-project` |
| "Where should a Discord bot for my group go?" | `/where` |
| "Turn the mining game idea into a Godot game" | `/promote` |
| "Move my old site in from D:/Old/site" | `/move-project` |
| "I'm done with farm-game" | `/archive-project` |
| "What's in here?" | `/projects` |

## Folders

| Folder | What goes there |
|---|---|
| `games/` | Your games, by engine (`games/<engine>/`, made with your first game in it), one game home each |
| `mods/` | Mods for other people's games, one folder per game |
| `emulators/` | Server emulators for other people's online games, one folder per game |
| `apps/` | Full applications: `web/`, `desktop/`, `bots/` |
| `tools/` | Utilities that do one job; `tools/scripts/` for one-file scripts |
| `frameworks/` | Your frameworks and libraries; a family of repos lives here as a suite |
| `assets/` | Shared assets: reusable sets, references, packs you sell, brands |
| `ideas/` | Game and app ideas before any code |
| `research/` | Reports and analysis |
| `external/` | Other people's repos, as `owner/repo` |
| `sandbox/` | Throwaway experiments |
| `archive/` | Finished or abandoned projects |
| `_meta/`, `_toolchains/`, `_cache/` | Templates and scripts; shared engines; shared caches you can empty any time |

## A game home

Each game is a plain folder, not a git repo. Only `game/` inside it is the repo, so back up this drive:

```
games/roblox/fish-dive/
├─ AGENTS.md  CLAUDE.md   the game's map and rules
├─ docs/                  design: pitch, systems, decisions
├─ game/                  the git repo (the Rojo project and place, or the Godot project)
├─ assets/                PSDs, .blend files, audio, AI generations: never in git
├─ saves/                 place snapshots (Roblox)
└─ builds/                exported builds (Godot)
```

## Where the rules live

- `AGENTS.md` is the source of truth for every agent: the map, owners, paths and hard rules.
- `_meta/docs/where-things-go.md` routes each kind of project and asset to its folder.
- Each category's `CLAUDE.md` (`games/CLAUDE.md`…) has the rules for that kind of project.
- `.claude/` holds the workstation's rules and skills; the guardrails live in your user settings.
- Each project's `.workstation` describes it (`_meta/docs/workstation-file.md`); the Workstation app lists them.
