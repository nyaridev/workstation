# WORKSTATION

- This folder is your home for every project: games, mods, apps, tools, frameworks, assets, ideas and research.
- Open your agent here (Claude Code, Codex…) and say what you want; one of seven skills puts it in the right place.
- Every project has a fixed home by what it is, so anything can be found again by kind.
- Nothing gets deleted, and nothing reaches GitHub without your yes; new repos are always private.
- The layout and rules are a starting point: when you work differently, your agent updates the rule.

## Example: a new Roblox game

You say "New Roblox game called Fish Dive". `/new-project` then:

1. Searches every project's `.workstation` for the same game under another name (`fish`, `dive`, `diving`), and offers
   to continue a match instead.
2. Shows one plan to confirm: `games/roblox/fish-dive/`, the owner from your `AGENTS.md`, and what gets created.
3. Makes `games/roblox/` with its rules, since this is your first Roblox game.
4. Writes the game home: `AGENTS.md`, `docs/`, `assets/`, `saves/` and `_dump/`.
5. Makes `game/` a Rojo project, builds the place `fish-dive.rbxl` and commits it.
6. Registers the game in `fish-dive/.workstation`, and asks before creating a private GitHub repo.

## First steps

1. Fill in the GitHub owners table in `AGENTS.md` (Names and owners) with your own account and orgs, and delete the
   rows you don't need. `gh api user --jq .login` shows your GitHub username.
2. Delete the categories you won't use, and set your own stacks (Make it yours, below).
3. Connect your machine to this folder (Set up a machine, below), so every session knows about it, not only the ones
   opened here.
4. Open the Workstation app and add this folder, or keep using it with your agent alone.

## Set up a machine

These steps connect a machine's agents and tools to this folder. Run the commands from this folder: PowerShell on
Windows, a shell on macOS and Linux. They add what's missing and never overwrite a file.

After moving the workstation, remove the old links from both `skills` folders and run step 2 again. Then fix the path in
every copy of `WORKSTATION.md` and in Cargo's `config.toml`.

1. **Global rules.** Copy `WORKSTATION.md` and `WRITING.md` from `_meta/templates/user-home/.agents/` to `~/.agents/`, and
   replace every `<workstation>` in the first with this folder's path. Then point each agent's own global file at both:

   | Agent | Global file | What goes in it |
   |---|---|---|
   | Claude Code | `~/.claude/CLAUDE.md` | the lines `@~/.agents/WORKSTATION.md` and `@~/.agents/WRITING.md` |
   | Codex | `~/.codex/AGENTS.md` | a copy of both files, one after the other |
   | Any other | its own global rules file | a copy of both files |

2. **Skills,** linked so `/new-project` and the others work in every session, not only the ones opened here.

   Windows:

   ```powershell
   foreach ($skill in Get-ChildItem .agents\skills -Directory) {
     foreach ($to in "$HOME\.claude\skills", "$HOME\.agents\skills") {
       New-Item -ItemType Directory -Force $to | Out-Null
       if (-not (Test-Path "$to\$($skill.Name)")) { New-Item -ItemType Junction -Path "$to\$($skill.Name)" -Target $skill.FullName | Out-Null }
     }
   }
   ```

   macOS and Linux:

   ```sh
   for to in ~/.claude/skills ~/.agents/skills; do
     mkdir -p "$to"
     for skill in .agents/skills/*/; do
       name=$(basename "$skill")
       [ -e "$to/$name" ] || ln -s "$PWD/.agents/skills/$name" "$to/$name"
     done
   done
   ```

3. **Claude Code settings.** Merge `_meta/templates/user-home/.claude/settings.json` into `~/.claude/settings.json`: the
   guardrails (ask before a push, a delete or a git command that throws work away, never a force-push…), auto memory off,
   no AI attribution in commits, and the setting that reads every `AGENTS.md`.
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

- **Folders:** keep the categories you use, delete the rest, and add your own. A new category gets an `AGENTS.md`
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
- `~/.agents/` has your rules for every session (`WORKSTATION.md`, and `WRITING.md` for commits, releases and docs), and
  `~/.claude/settings.json` the guardrails.
- Each project's `.workstation` describes it (`_meta/docs/workstation-file.md`); the Workstation app lists them.
