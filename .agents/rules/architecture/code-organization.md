# Code organization

## File size

- `scripts/check.py` warns over 1000 lines and fails over 1200. Between the two, split when there's a clear seam, or say
  why you kept it whole. Split along responsibilities, updating every use in the same step.
- Before adding to a file over 1000 lines, split it first or put the new code in its own file.

## One job per file

- Each file does one thing and its name says what. `main.rs` only wires things up.
- A feature that outgrows a file becomes a folder: `mod.rs` holds its state and what others call, and each part gets a
  file.
- Tests sit at the end of their file, or in `tests.rs` beside it when they run a whole window.

## Section order

1. Header comment (`//!`): 1–3 lines on what the file is for.
2. Imports.
3. Constants, then types.
4. Private helpers.
5. Public API, each item with a one-line doc comment.
6. Tests.

Sections are marked with `// ── Name ───────` dividers. Skip the ones a file doesn't need; files under about 40 lines may
skip dividers altogether.

```rust
//! Workstations: the user's list of workstations, saved in the app's data folder.

// ── Imports ───────────────────────────────
use std::path::Path;

// ── Constants ─────────────────────────────
const LIST: &str = "workstations.json";

// ── Public API ────────────────────────────
/// The saved list, empty when there's none yet.
pub fn list(config_dir: &Path) -> Result<Listing, String> {
```

## Comments and naming

- Comment why, not what, in one short line. No commented-out code, no stray `println!`.
- The same thing has the same name in both crates: `Workstation`, `Project`, `root`, `kind`.
