# games/roblox/

Roblox games, one game home each (`games/AGENTS.md`), built with Rojo. That's the kit's default toolchain: if you
build Roblox games another way, change this file and `/new-project` → `types/roblox.md`.

## A Roblox game home

| Folder | What |
|---|---|
| `game/` | The repo: a Rojo project (`default.project.json`, `src/`), the place `<name>.rbxl` it builds, and the repo's own `AGENTS.md` |
| `assets/` | GFX and SFX sources, as `<type>/<use>/<asset>/` (`games/AGENTS.md`), and marketing art |
| `saves/` | Place snapshots, `YYYY-MM-DD_note.rbxl` |

## New game

Follow `/new-project` → `types/roblox.md`.

## Uploads

- **Nothing goes to Roblox until the user asks** for that exact kind of upload: assets, Models, packages, publishing. Say
  what will be created, where and under which owner, and wait for a clear yes.

## What's known about Roblox

Use this topic table with the knowledge locations below.

| File | Read it before you… |
|---|---|
| `studio-mcp.md` | run code, play-test, capture the screen or send input through the Roblox Studio MCP |
| `uploads.md` | prepare, upload or download an image, sound, animation or mesh |
| `engine-facts.md` | write billboards, scaled or wrapped text, custom fonts, CSG or part-overlap checks, or load `rbxasset://` files |

## Working on a game

- **Code rules** come from `game/AGENTS.md` and its rules folder. Run the project's tools (`rojo`, `selene`,
  `stylua`) from inside `game/`.
- **Toolchain:** pin tools in `rokit.toml` (`rokit add rojo-rbx/rojo`…). Run `rokit install` in a fresh clone.
- **Snapshots:** before risky place edits or Studio experiments, copy `game/<name>.rbxl` to
  `saves/<YYYY-MM-DD>_<note>.rbxl`.
- **Assets:** design and export in `assets/`, upload to Roblox, then write the `rbxassetid` on the asset's card before
  using it in code. Images from AI tools start in `assets/_inbox/`.

## Knowledge locations

Read matching topics in `.agents/knowledge/kit/`, then existing `.agents/knowledge/` notes and
`.agents/knowledge/local/`. Record new observations only in `local/`. Preserve differing observations
with their version and environment. Flag conflicts for review before using them.
