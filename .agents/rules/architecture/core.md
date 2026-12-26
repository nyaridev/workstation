# Core (`crates/workstation-core/`)

- No window code. Functions take plain paths (the data folder, a workstation's root) and return a value, or an error text
  the user can read as it is.
- Paths that reach the window are relative to the workstation, with forward slashes and a trailing slash
  (`games/roblox/fish-dive/`). Turn one back into a folder with `paths::folder_of`, which refuses to leave the
  workstation or follow a link. Compare paths with `same_path`: each system has its own rules.
- Save JSON through a temp file renamed over the old one, as `settings.rs` does. A settings file that's missing or broken
  gives the defaults, and each field is checked on its own.
- A read over many files or repos is slow: it's called from a background job, never while drawing (`window.md`).
- The app's only network calls are in `release.rs`, and git's own.
- Tests sit in their file and build fake workstations with `testing.rs`'s `Temp`.

### `.workstation` files

- `docs/workstation-file.md` is the format. `scan/registry.rs` is the only writer: documented key order, two-space
  indent, no path, unknown keys kept.
- One that doesn't parse is reported with its path and line, and never overwritten.

### Git

- Every run goes through `git.rs`'s helpers, which never open a console, never ask for a password in one nobody sees,
  and take no locks while reading.
- Starting git costs about 30 ms on Windows: read what one run can give, never one run per number.
- Only `pull` changes a repo. Never fetch, merge, rebase, reset or check out. Long lists are read in pages.

## How to add a .workstation field

1. Add the key to `docs/workstation-file.md` (the Fields table and both examples) and
   `kit/_meta/templates/workstation-file/`.
2. Add it in `scan/registry.rs`, in the documented order, with a test.
3. Show it in `crates/workstation/src/projects/`, with a made-up value in `fake/made_up.rs`.
4. If agents must fill it, update the workstation's `.agents/rules/registry.md` and the kit's copy.

## How to add a project kind

1. Add its place and its name to `scan/layout.rs`.
2. Add a folder for it to the fake workstation in the scan tests.
3. Make the same change in the workstation's `_meta/scripts/scan-projects.ps1` and in `kit/`.
4. Give it a group and an icon in `crates/workstation/src/projects/`.
