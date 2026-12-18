# games/

Every game is a **game home** at `games/<engine>/<game>/`: a plain folder, never a git repo. Each engine folder has
its own `AGENTS.md` (toolchain, repo shape, builds, and a list of what's known about the engine). An engine's
folder (kebab-case: `roblox/`, `godot/`, `unreal/`) is made with its first game, from the `engine-roblox` or
`engine-godot` template, or the generic `engine` one filled in for that engine (`/new-project`, `/clone-project`).

## A game home

| Folder | What | In git? |
|---|---|---|
| `AGENTS.md` | The game's map and rules: what it is, which folder is which repo, how to run it | no |
| `docs/` (+ `game.json`, `features/`) | Design: pitch, systems, decisions, feature specs | no |
| `game/` | **The game's repo**: the Roblox project (Rojo) or the Godot project | its own repo |
| `assets/` | Sources and working files: PSD, `.blend`, raw and edited audio, AI generations | no |
| `saves/` | Roblox place snapshots | no |
| `builds/` | Exported builds, one folder per version, plus `CHANGELOG.md` | no |
| `_dump/` | What the game no longer uses, from `game/` too (`.agents/rules/safety.md`) | no |
| `tools/<name>/`, `wiki/`, `site/` | Companions for this game only | each its own repo, if code |

The table is a menu: `/new-project` makes the usual set, and other folders come when the game needs them, each with a
row in the game's `AGENTS.md` map. Only `game/` is in git, so everything else needs the drive's backup.

## Assets

`assets/` has one layout in every game, set out in its `README.md`: `_inbox/`, `_reference/`, `_templates/`, type
folders made when first needed (`<type>/<use>/<asset>/` with `source/`, `export/` and an `asset.yaml` card), and
`marketing/`.

- **Edit only the source,** then re-export. Engines that import files (Godot) get a copy of `export/` in the repo at
  the same path (`game/assets/<type>/<use>/<asset>/`); on Roblox the export is uploaded and its `rbxassetid` goes on
  the card.
- **One card per asset,** copied from `_templates/asset.yaml`. Sets of small related files (an icon set, a button kit)
  share one folder and one card.
- **An asset two games use** moves to `assets/library/`, and each game copies it.
- **AI generations** land in `assets/_inbox/` first, with the prompt or script beside them.
- Names inside asset folders are `snake_case`, after the asset (`oxygen_tank.psd`, `oxygen_tank.png`).

## Design and status

A game home can keep its status in `docs/game.json` too. It runs `planning` → `prototyping` → `in-development` →
`released` → `on-hold` → `archived`. Keep it in step with the `status` in the home's `.workstation`, which has no
`archived`: the `archive/` folder says that.

## Working here

- Open a session on the game home for design, asset or mixed work, and on the folder you code in for code (`game/`, or
  `game/<folder>/` when it has its own rules): git features work there.
- A game home's `AGENTS.md` map names the rules below it, which a session on the home doesn't load by itself. Keep it
  current (`.agents/rules/instructions.md`).
- **What you learn about an engine** (a quirk, a limit, how to do something) goes in `games/<engine>/.agents/knowledge/`,
  in the file that covers it, so the next game has it. A new file gets a row in the engine's `AGENTS.md`.
- For a partner studio's game, nothing personal goes inside `game/`. The user's art, saves and tools stay in the game
  home.
- Before a risky change, snapshot the place (Roblox) or commit (Godot).
