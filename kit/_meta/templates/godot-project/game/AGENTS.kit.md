# AGENTS.md — {{Title}} (game)

The Godot project and git repo of {{Title}}. The game home around it (`../AGENTS.md`) holds the design docs, asset
sources and builds.

## Layout

| Folder | What |
|---|---|
| `src/` | Code, scenes, data and translations, grouped by feature; `src/main/main.tscn` boots the game |
| `assets/` | Game-ready copies of `../assets/**/export/`, at the same paths. Never edited here |
| `.claude/` | Claude Code settings for sessions opened on `game/`: `settings.json` (the Godot and sync commands; committed) and `settings.local.json` (rules that name paths on this PC; not committed) |

Add only when needed: `addons/` (third-party plugins), `tests/` (headless tests, never exported) and `docs/` (with a
`.gdignore` so Godot skips it).

## Conventions

- GDScript with static types. Files and functions in `snake_case`; classes and nodes in `PascalCase`.
- Commit `*.import` and `*.uid` files; never `.godot/`.
- `godot` is the Godot 4.7 console build, on your PATH.
- Before finishing, run `godot --headless --path . --quit`. It must print no errors.
