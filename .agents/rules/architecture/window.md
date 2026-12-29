# Window (`crates/workstation/`)

A view is a function from `App` to what's drawn. It never reads the disk or runs a program: a click starts a background
job with `Jobs::run`, whose result comes back to change `App`. Anything slower than a moment on the window's thread
stutters every animation. A job that crashes comes back as an error too: end what waits for it there.

What the app saves for itself goes through `Jobs::save`, one after the other, or an older change can land last. A setting
goes through `preferences::save`, which also takes back what couldn't be saved.

Every handler that runs draws the whole view again. One that fires while the pointer moves or the list scrolls (a hover)
calls `tx.live_only()` unless what's on screen changed; a test in `projects/tests.rs` checks it.

The project list has to stay quick with thousands of projects:

- `projects/list.rs` builds only the rows near the window, as one `virtual_rows` list. A row is built while the window is
  laid out, too late to add to `layer`: `open_over` does that for the row with a menu or form open.
- Keep it the only virtual list in the window: this Rune draws wrongly with two (`list.rs` says why).
- What takes a look at every project (sorting, nesting, counting) is done once per scan, in the scan's job (`Listed`).
- `projects/reads.rs` decides which repos git reads, and when. Don't read them all from anywhere else.

## Resizing

The window draws inside the drag itself, so a slow step holds its edge back. Aim for 6 ms a step (a 164 Hz screen).

- Never read `cx.window_size()` in a view: it runs the view again at every step. It alone follows the size, and only
  while something is open over the window; a test in `shell/tests.rs` checks it.
- What changes at a width glides there: `on_layout_any` sets a `Live` size, as `Spread` does for the list's columns
  (`projects/line.rs`). A view that runs again at that width would switch them at once: Rune lands all that moves in the
  frame of a resize.
- A size taken from `on_layout` draws one frame late, so what's sized by it shakes. Read it with `layout_with` too.
- A window dragged to a size must look like one opened at it: `--script` with
  `[{"t": 0.5, "type": "resize", "dw": -350, "dh": -180, "dur": 0.4}]` and `--snap`, against `--size`. `--trace <file>.jsonl`
  gives the time of each frame.

## Motion

Nothing on screen jumps: what opens, closes or moves eases there, on the timings of `motion.rs`.

- What opens in place goes through `motion::fold`, drawn when it's shut too. What takes another's place (a tab, a view)
  goes through `motion::page`, with a key of its own.
- Rune only eases what a click or a key causes. A change from `poll` or a job lands at once unless it calls
  `tx.animated()`. Everything that changes in the same frame as typing lands at once too, whatever it calls: do it
  a frame later, as the search does (`projects::poll`).
- Key every part whose neighbors come and go. Without keys Rune pairs parts by their place, so one that's added
  makes the next take its neighbor's size and shrink from there (a circle stretched out of a line of text).
- Text that moves slowly needs `pixel_snap(false)` and `pixel_snap_offset(false)` (`pan.rs`), or it steps from pixel
  to pixel.
- A drag moves a `Live` value and calls `tx.live_only()` (`panels.rs`): drawing the whole view at every step lags.
- A new surface that looks the same under the pointer goes through `theme::unhovered`, or it changes theme ahead of the
  rest.
- `--script <events>.json --strip <file>.png` records a change frame by frame, by the same rules as the window. In
  `Runtime` tests a job's change eases too, so a passing test is no proof.

## Seeing it

- `target/debug/workstation.exe --scene <name> --size 1200x780 --settle --snap <file>.png` draws a scene of made-up data
  to a picture, without a window. `fake/mod.rs` lists the scenes: add one for a new state. An entrance animation still
  shows its first frame with `--settle`; use `--at 2` there.
- `--data-dir <folder>` runs the real app on settings of its own, beside an installed copy.
- Tests run a window without a screen (`projects/tests.rs`). A window at rest must stop drawing: one of them checks it.
- A wait that many events in a row ask for (a resize, a hover) takes a key from `app.rs` and `tx.wake_after_key`, or each
  event leaves one of its own. `fake::waits` counts them.

## iro-ui and Rune

- The UI is iro-ui in the clean style. Every control is one of its components and every icon is in its `icons`. A
  control it lacks is added to iro-ui first. Colors and sizes come from its `--iro-*` tokens (`theme.rs`), never raw.
- Enter in a text field goes through `shell::on_enter`: `on_commit` also comes when the field is left, and `on_submit` on
  the built field does nothing. Empty a field with `replace_text("")`: a new `TextEdit` loses the focus.
- A piece drawn here from iro-ui's own nodes, because its component can't do something, says what in a `shortcut:`.
- Give items that come and go, and anything beside them, a `.key(…)`: a debug build warns when one is missing.
- Questions use the confirm dialog, short results a toast, lasting notices the strip under the header. Tooltips are
  iro-ui's.
- Updating iro-ui: change the tag in `Cargo.toml`, and the Rune `rev` to the one that version of iro-ui names, or two
  copies of Rune end up in the app. Read iro-ui's `CHANGELOG.md` first, and look at every scene after.

## Desktop window

- On Windows the window is transparent and `shell::corners` rounds it, except when it's maximized or snapped. Draw
  everything inside what it clips. `system/edge.rs` has the system draw nothing around it and leave it no border: a
  band 5 px inside the edge resizes the window, so no button there gets a click.
- `shell/curtain.rs` opens and closes the window with iro-ui's window effect. Close, minimize or quit from the window
  through `curtain::close`, `curtain::minimize` and `curtain::quit`, never `tx.close_window()`, `tx.minimize()` or
  `tx.quit()`, or it's gone before the effect.
- The header is the title bar. It follows `Frame`: `Custom` draws the window buttons, `Overlay` (macOS) leaves room for
  the system's, `Native` is a plain header. The pages stay in the window's middle because both ends take the same room:
  what's added goes inside an end (`side`), padding too.
- A row the user acts on has a context menu with the same actions as its buttons. Every entry has an icon (one without
  hides them all), and a menu of four or more is split into sections.
- Every control has a label, the keyboard works, and color is never the only signal.
- Anything outside the installed app (the start entry, updates) is skipped unless `config::INSTALLED`.

## How to add a view

1. Create a folder with its state and its view function, and put the state in `App`.
2. Add it to `View` in `app.rs` and where `shell/` picks what to draw.
3. Add its scenes to `fake/`.

## How to add a setting

1. Add the field in the core's `settings.rs`, with its default, its check and a test.
2. Add its row in `settings/app.rs`. What it does goes in the row's own hint.
