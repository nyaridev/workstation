# A godot-rust game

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
- **Cargo's build dir** is set for the whole machine (`.configs/README.md`), so only final binaries land in
  `crates/target/`. Never set `build-dir` in a repo: it would override that cache.
- **One check command** builds the library, imports and runs every Godot test in one headless launch, beside the
  Rust checks (a `cargo xtask check`).
- **A fresh project's first `--import` can crash on exit** after registering the extension (seen with Godot 4.7.2 and
  godot-rust 0.5.6); the next import is clean. When `.godot/extension_list.cfg` is missing, import twice.
- **Hot reload** on Windows: Godot loads a copy of the library (`~<name>.dll`), so `cargo build` goes through while
  the editor is open. The editor picks the new library up when its window gets focus, so a headless editor can't
  show it.
