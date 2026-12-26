# Window (`crates/workstation/`)

A view is a function from `App` to what's drawn. It never reads the disk or runs a program: a click starts a background
job with `Jobs::run`, whose result comes back to change `App`. Anything slower than a moment on the window's thread
stutters the backdrop and every animation.

## Seeing it

- `target/debug/workstation.exe --scene <name> --size 1200x780 --settle --snap <file>.png` draws a scene of made-up data
  to a picture, without a window. `fake/mod.rs` lists the scenes: add one for a new state. An entrance animation still
  shows its first frame with `--settle`; use `--at 2` there.
- `--data-dir <folder>` runs the real app on settings of its own, beside an installed copy.
- Tests run a window without a screen (`projects/tests.rs`). A window at rest must stop drawing: one of them checks it.

## iro-ui and Rune

- The UI is iro-ui in the clean style. Every control is one of its components and every icon is in its `icons`. A
  control it lacks is added to iro-ui first. Colors and sizes come from its `--iro-*` tokens (`theme.rs`), never raw.
- A piece drawn here from iro-ui's own nodes, because its component can't do something, says what in a `shortcut:`.
- Give items that come and go, and anything beside them, a `.key(…)`: a debug build warns when one is missing.
- Questions use the confirm dialog, short results a toast, lasting notices the strip under the header. Tooltips are
  iro-ui's.
- Updating iro-ui: change the tag in `Cargo.toml`, and the Rune `rev` to the one that version of iro-ui names, or two
  copies of Rune end up in the app. Read iro-ui's `CHANGELOG.md` first, and look at every scene after.

## Desktop window

- The header is the title bar. It follows `Frame`: `Custom` draws the window buttons, `Overlay` (macOS) leaves room for
  the system's, `Native` is a plain header.
- A row the user acts on has a context menu with the same actions as its buttons.
- Every control has a label, the keyboard works, and color is never the only signal.
- Anything outside the installed app (the start entry, updates) is skipped unless `config::INSTALLED`.

## How to add a view

1. Create a folder with its state and its view function, and put the state in `App`.
2. Add it to `View` in `app.rs` and where `shell/` picks what to draw.
3. Add its scenes to `fake/`.

## How to add a setting

1. Add the field in the core's `settings.rs`, with its default, its check and a test.
2. Add its row in `settings/app_tab.rs`. What it does goes in the row's own hint.
