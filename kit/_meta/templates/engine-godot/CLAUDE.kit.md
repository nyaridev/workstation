# games/godot/

Godot games, one game home each (`games/CLAUDE.md`). This file came from the `engine-godot` template with the first
Godot game; it's yours to change.

## Engine

Godot binaries live in `_toolchains/godot/<version>/`. The kit's default is **4.7-stable**: install it there, or change this file, `/new-project` →
`types/godot.md` and the `godot-project` template to your version.

| Use | Path |
|---|---|
| Editor | `_toolchains/godot/4.7-stable/Godot_v4.7-stable_win64.exe` |
| CLI with console output (headless runs, imports, exports) | `godot`: the shim in `_toolchains/bin/` (on PATH), which wraps `…/Godot_v4.7-stable_win64_console.exe` |

Committed files in a `game/` repo call it `godot`, never by path (`AGENTS.md` → Paths).

Each game names its version in its `AGENTS.md` and in `project.godot` (`config/features`). A new version goes in its
own folder; never overwrite a version a game still uses.

## A Godot game home

| Folder | What |
|---|---|
| `game/` | The repo **and** the Godot project (`project.godot` at its root): `src/` (code, scenes, data and translations, by feature) and `assets/` (game-ready copies only). Beside them only when needed: `addons/` (third-party plugins, where Godot expects them), `tests/` (headless tests, never exported) and `docs/` (ADRs, with a `.gdignore` so Godot skips it) |
| `assets/` | Sources by type, use and asset (`games/CLAUDE.md`), each asset with `source/` and `export/` |
| `builds/` | `builds/<version>/<name>-<version>.exe`, plus `builds/CHANGELOG.md` |

## A godot-rust game

A game with Rust through godot-rust (GDExtension) keeps one root: `game/` is the repo, the Godot project and the
Cargo workspace at once.

| In `game/` | What |
|---|---|
| `project.godot`, `Cargo.toml` | Side by side at the root, so `godot --path game` and `cargo` from `game/` both work |
| `<game>.gdextension` | Loads the library from `res://crates/target/<debug\|release>/`, with `reloadable = true` (hot reload) |
| `crates/` | The Rust crates, with a `.gdignore` so Godot never scans them |
| `.cargo/config.toml` | `target-dir = "crates/target"`, so the built library sits under that `.gdignore` and stays hidden after `cargo clean`; a `cargo xtask` alias |
| `rust-toolchain.toml`, `clippy.toml`, `rustfmt.toml` | The toolchain, lint config and formatting, read by every crate |

- **Pin godot-rust exactly** (`godot = "=0.5.6"`) with the `api-4-<minor>` feature for the engine's version: its
  bindings come ready-made, so no libclang is needed. Raise the pin only after a test on the new version.
- **Cargo's build dir** may be set for the whole workstation (`_cache/README.md`), so only final binaries land in
  `crates/target/`. Never set `build-dir` in a repo: it would override that cache.
- **One check command** builds the library, imports and runs every Godot test in one headless launch, beside the
  Rust checks (a `cargo xtask check`).
- **A fresh project's first `--import` can crash on exit** after registering the extension (seen with Godot 4.7.2 and
  godot-rust 0.5.6); the next import is clean. When `.godot/extension_list.cfg` is missing, import twice.
- **Hot reload** on Windows: Godot loads a copy of the library (`~<name>.dll`), so `cargo build` goes through while
  the editor is open. The editor picks the new library up when its window gets focus, so a headless editor can't
  show it.
- **`godot` is a `.cmd` shim:** a Rust tool's `Command::new("godot")` doesn't find it; look it up on PATH
  (`godot.exe`, `godot.cmd`, `godot`).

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
- **Never open a visible Godot window while testing** (screenshots, `--write-movie`, galleries, two-player runs): it takes focus
  from the user, even off-screen. Run windowed checks on a hidden desktop (a small script that starts Godot there)
  with output to a scratch log; headless runs need nothing.
- If `game/assets/` grows large, turn on Git LFS for it in that game only, and say so in its `AGENTS.md`.
