# games/godot/

Godot games, one game home each (`games/AGENTS.md`). This file came from the `engine-godot` template with the first
Godot game; it's yours to change.

## Engine

Godot builds live in `_toolchains/godot/<version>/` (`_toolchains/README.md`). The kit's default is **4.7-stable**:
install it there, or change this file, `/new-project` → `types/godot.md` and the `godot-project` template to your
version. `godot`, the shim in `_toolchains/bin/` on PATH, runs its console build; `godot --path game -e` opens the
editor. Committed files in a `game/` repo call it `godot`, never by path (`AGENTS.md` → Paths).

Each game names its version in its `AGENTS.md` and in `project.godot` (`config/features`). A new version goes in its
own folder; never overwrite a version a game still uses.

## A Godot game home

| Folder | What |
|---|---|
| `game/` | The repo **and** the Godot project (`project.godot` at its root), laid out as its `AGENTS.md` says: code by feature in `src/`, game-ready copies only in `assets/` |
| `assets/` | Sources by type, use and asset (`games/AGENTS.md`), each asset with `source/` and `export/` |
| `builds/` | `builds/<version>/<name>-<version>.exe`, plus `builds/CHANGELOG.md` |

## What's known about Godot

Use this topic table with the knowledge locations below.

| File | Read it before you… |
|---|---|
| `godot-rust.md` | start or build a game with Rust code, or touch its `.gdextension`, Cargo config or hot reload |
| `engine-facts.md` | save screenshots from a running game, or start `godot` from another program |

## Rules

- Edit assets in `assets/`, never in `game/assets/`. Re-export, then copy `export/` to the same path under
  `game/assets/`. Once there are more than a few assets, put a sync script in `assets/_tools/`.
- Commit `*.import` and `*.uid` files; ignore `.godot/`.
- **Headless checks:**
  - `godot --headless --path game --import` imports resources and quits.
  - `godot --headless --path game --quit` runs one frame and reports script errors.
- **Exports:** `godot --headless --path game --export-release "<preset>" <output>`, with presets in
  `game/export_presets.cfg`. Export templates for the version must be installed (the editor's Export dialog does this).
- Every build bumps `config/version` in `project.godot` and adds an entry to `builds/CHANGELOG.md`.
- **Never open a visible Godot window while testing** (screenshots, `--write-movie`, galleries, two-player runs): it
  takes focus from the user, even off-screen. Run windowed checks on a hidden desktop (a small script that starts Godot there)
  with output to a scratch log; headless runs need nothing.
- If `game/assets/` grows large, turn on Git LFS for it in that game only, and say so in its `AGENTS.md`.

## Knowledge locations

Read matching topics in `.agents/knowledge/kit/`, then existing `.agents/knowledge/` notes and
`.agents/knowledge/local/`. Record new observations only in `local/`. Preserve differing observations
with their version and environment. Flag conflicts for review before using them.
