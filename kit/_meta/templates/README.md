# Templates

- These templates scaffold every new project, so each kind starts with the same files and agent rules.
- `_meta/scripts/new-from-template.ps1` applies them in order, a later one overwriting an earlier one file by file.
- The script's header lists its options and placeholders; the `/new-project` recipes say which templates to combine.

Example, a new Godot game home with its project in `game/`:

```powershell
pwsh -NoProfile -File _meta/scripts/new-from-template.ps1 -Template game-home,game-godot,godot-project -Destination games/godot/mining-game -Name mining-game
```

| Template | For | Used with |
|---|---|---|
| `engine/` | An engine folder's `CLAUDE.md` (`games/<engine>/`), with prompts to fill in for that engine | alone, with an engine's first game |
| `engine-roblox/`, `engine-godot/` | The same, already filled in for Roblox (Rojo) and Godot | instead of `engine/` |
| `game-home/` | Any game home | first, for every game |
| `game-roblox/` | The Roblox overlay: its map, a pointer to the rules in `game/`, `saves/` | after `game-home` |
| `game-godot/` | The Godot overlay: its map, commands and `builds/` | after `game-home` |
| `godot-project/` | The Godot project in `game/` (new games only, not clones) | after `game-godot` |
| `repo-base/` | Any repo: agent files, README and git settings | first, for repos |
| `tool-python/` | A Python tool run with uv | after `repo-base` |
| `mod/` | A mod repo | after `repo-base` |
| `mod-home/` | A mod home | alone |
| `emulator-home/` | An emulator home | alone |
| `suite/` | A framework suite's plain folder | alone |
| `asset-set/` | A library set's card and folders | alone |
| `research/` | A research study | alone |
| `idea/` | An idea's `README.md`: pitch, audience, open questions | alone |
| `workstation-file/` | A project's `.workstation` | last, for every project (`-Merge`) |
| `dump/` | A project's `_dump/` (`.claude/rules/safety.md`) | last, with `workstation-file` (`-Merge`) |
| `user-claude/` | Your `~/.claude/` files: where projects live, how you work, the guardrails | by hand, once per PC (`README.md`) |

Roblox repos come from `rojo init`, and web and desktop apps from their official generators, with `repo-base` added on
top using `-Merge`.

## Writing templates

- Keep them short: a project's files say only what's specific to it, since the category's `CLAUDE.md` already loads.
- HTML comments (`<!-- -->`) in the Markdown are prompts to fill in; Claude Code strips them from its context.
- The guardrails aren't copied in: they live in the user settings (`CLAUDE.md`). A template's `.claude/settings.json`
  allows only its engine's commands (`godot` and the asset sync script).
- A template that becomes a committed repo (`godot-project/game/`) holds no paths to this machine (`AGENTS.md` →
  Paths). Anything that would name one goes in its `settings.local.json`, which git ignores.
