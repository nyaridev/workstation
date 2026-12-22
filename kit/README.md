# WORKSTATION

- This folder is your home for every project: games, mods, apps, tools, frameworks, assets, ideas and research.
- Open your agent here and say what you want; one of seven skills puts it in the right place.
- Every project has a fixed home by what it is, so anything can be found again by kind.
- Nothing gets deleted, and GitHub writes require your yes; new repos are always private.
- Adapt the starter rules to your workflow. Review shared changes and keep private findings separate.

## Example: a new Roblox game

You say "New Roblox game called Fish Dive". `/new-project` then:

1. Searches every project's `.workstation` for the same game under another name (`fish`, `dive`, `diving`), and offers
   to continue a match instead.
2. Shows one plan to confirm: `games/roblox/fish-dive/`, the owner from your `AGENTS.md`, and what gets created.
3. Makes `games/roblox/` with its rules, since this is your first Roblox game.
4. Writes the game home: `AGENTS.md`, `docs/`, `assets/` and `saves/`.
5. Makes `game/` a Rojo project, builds the place `fish-dive.rbxl` and commits it.
6. Registers the game in `fish-dive/.workstation`, and asks before creating a private GitHub repo.

## First steps

1. Fill in the GitHub owners table in `AGENTS.md` (Names and owners) with your own account and orgs, and omit the
   rows you don't need. `gh api user --jq .login` shows your GitHub username.
2. Choose the categories you will use, and set your own stacks (Make it yours, below).
3. Connect your machine to this folder (Set up a machine, below), so every session knows about it, not only the ones
   opened here.
4. Open the Workstation app and add this folder, or keep using it with your agent alone.

## Upgrade an existing workstation

Follow `_meta/docs/sync.md`. Stage a clean kit separately and preview the changes before applying them.

## Set up a machine

1. Keep one copy of `WORKSTATION.md`, `WRITING.md` and `SAFEGUARDS.md` in `~/.agents/`. Use the files in `_meta/templates/user-home/.agents/` on a new machine and replace `<workstation>` with the absolute root.
   Compare and merge existing files by hand. Keep local preferences and safety settings.
2. Point your runtime's global instructions at `~/.agents/WORKSTATION.md`. Require reading `~/.agents/WRITING.md`
   before writing. Load `AGENTS.md` along the direct project path. If imports are unavailable, use a short
   instruction to read those files. Verify the paths from a nested project.
3. Register each folder under `.agents/skills/` in your runtime's skills directory. Use a directory link where
   supported. Check existing targets before linking. Otherwise follow the skill paths in `AGENTS.md` directly.
   Apply the safeguards from the global instructions in local runtime settings. Disable persistent memory.
   In Claude Code, register `_meta/scripts/block-pasted-code.py` as a `PreToolUse` hook for `Bash`, so commands with
   pasted code, file contents or a chained deletion go back to the agent instead of stopping for your approval. The top
   of the file has the command.
   Run the following optional commands from the workstation root.
4. **Cargo,** if you use Rust: your Cargo config includes the shared one (`.configs/README.md`).

   Windows:

   ```powershell
   $cargo = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$HOME\.cargo" }
   if (Test-Path "$cargo\config.toml") { "Add the include line to $cargo\config.toml yourself" } else {
     New-Item -ItemType Directory -Force $cargo | Out-Null
     [IO.File]::WriteAllText("$cargo\config.toml", "include = [{ path = `"$($PWD.Path.Replace('\', '/'))/.configs/.cargo/config.toml`", optional = true }]`n")
   }
   ```

   macOS and Linux:

   ```sh
   cargo_home="${CARGO_HOME:-$HOME/.cargo}"
   if [ -e "$cargo_home/config.toml" ]; then echo "Add the include line to $cargo_home/config.toml yourself"; else
     mkdir -p "$cargo_home"
     printf 'include = [{ path = "%s/.configs/.cargo/config.toml", optional = true }]\n' "$PWD" > "$cargo_home/config.toml"
   fi
   ```

   In a config file you already have, the `include` line goes at the very top, before the first `[section]`.
5. **Shims:** put `_toolchains/bin/` on your PATH (`_toolchains/README.md`).

## Make it yours

- **Folders:** use the categories you need and add your own. A new category gets an `AGENTS.md`
  with its rules and a row in `_meta/docs/where-things-go.md`.
- **Stacks and engines are defaults:** the app stack in `apps/AGENTS.md`, the Python shape in `tools/AGENTS.md`, and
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
| `.agents/`, `.configs/` | Rules and skills for agents; tool configs every project shares |

## A game home

Each game is a plain folder, not a git repo. Only `game/` inside it is the repo, so back up this drive:

```
games/roblox/fish-dive/
├─ AGENTS.md              the game's map and rules
├─ docs/                  design: pitch, systems, decisions
├─ game/                  the git repo (the Rojo project and place, or the Godot project)
├─ assets/                PSDs, .blend files, audio, AI generations: never in git
├─ saves/                 place snapshots (Roblox)
└─ builds/                exported builds (Godot)
```

## Where the rules live

- `AGENTS.md` is the source of truth for every agent: the hard rules, owners and paths, and what to read when.
- `_meta/docs/where-things-go.md` routes each kind of project and asset to its folder.
- Each category's `AGENTS.md` (`games/AGENTS.md`…) has the rules for that kind of project.
- `.agents/` holds the workstation's rules and skills, and `games/<engine>/.agents/knowledge/` what's known about an
  engine.
- `~/.agents/` holds the global rules and writing guide.
- Each project's `.workstation` describes it (`_meta/docs/workstation-file.md`); the Workstation app lists them.
