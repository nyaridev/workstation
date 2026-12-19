# games/rust/

Games written in Rust, one game home each (`games/AGENTS.md`). A game here may use its own engine or Rust engine
crates (Bevy, wgpu…); each game's `AGENTS.md` says which.

## Toolchain

Rust comes from **rustup** (per user, not in `_toolchains/`): `rustup`, `cargo` and `rustc` are on PATH
(`rustc --version` shows the stable one). Once a game has code, its `game/rust-toolchain.toml` pins the version it
builds with, so a rustup update never changes a build by surprise. Committed files call `cargo`, never a path (`AGENTS.md` →
Paths).

## A Rust game home

| Folder | What |
|---|---|
| `game/` | The repo **and** the Cargo workspace (`Cargo.toml` at its root, crates in `crates/`) |
| `wiki/` | The project wiki, beside the code, when the game has one |
| `assets/` | Sources by type, use and asset (`games/AGENTS.md`), each with `source/` and `export/` |
| `builds/` | `builds/<version>/` with the release binaries, plus `builds/CHANGELOG.md` |

## Rules

- **One check command** per game runs everything before a task is done: `cargo fmt --all --check`,
  `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`, plus `cargo deny check` once
  the game has dependencies. The game's `AGENTS.md` names it.
- Edit assets in `assets/`, never in `game/assets/`. Re-export, then copy `export/` to the same path under `game/`.
- **Builds:** `cargo build --release` (or the game's own build command), copied to `builds/<version>/`. Every build
  bumps `version` in the workspace `Cargo.toml` and adds an entry to `builds/CHANGELOG.md`.
- `target/` is never committed. Report large build folders for the user to review.

## Knowledge locations

Read matching topics in `.agents/knowledge/kit/`, then existing `.agents/knowledge/` notes and
`.agents/knowledge/local/`. Record new observations only in `local/`. Preserve differing observations
with their version and environment. Flag conflicts for review before using them.
