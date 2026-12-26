# Window (React + iro-ui)

The window shows what the main process sends and passes clicks on. It has no Node: it doesn't read files, decide or
parse.

- Everything it asks goes through `backend` and `onEvent` in `src/lib/backend.ts`. A refused call rejects with a text
  the user can read.
- In a browser (`pnpm dev`), `fakeBridge.ts` answers instead. A new state to preview is a URL flag, listed in its header.
- Sorting, filtering and grouping what it was sent is fine for display. Anything that changes data is a command.

## iro-ui

- The UI is iro-ui in the clean style. Every control is one of its components and every icon comes from
  `iro-ui/icons`. A control it lacks is added to iro-ui first. No inline `<svg>`: `icon()` makes the window glyphs, and
  the mark is `assets/brand/icon.svg` as an `<img>`.
- App CSS is layout only, in `src/styles.css` or the view's own `<view>.css`, with `--iro-*` tokens and no raw colors or
  sizes (a 1px line and the `sr-only` box aside). A rule that reaches into an iro-ui class says why, as a `shortcut:`.
- Questions use `AlertDialog`; short results `toast`; lasting notices `NoticeBanner` under the header or `Notice` inside
  a view. Tooltips are iro-ui's `Tooltip`, never a `title` attribute.
- Updating it: change the tag in `package.json` (`github:nyaridev/iro-ui#vX.Y.Z&path:/web`), read its `CHANGELOG.md`
  first, and look at every view after. Never install it from a path or a branch.

## Desktop window

- Text can't be selected and keeps the arrow cursor, except in fields. Mark text worth copying (a path, an error) with
  the `selectable` class: the main process gives it and fields their right-click menu.
- A row the user acts on has an iro-ui `ContextMenu` with the same actions as its buttons.
- Every control has a label, the keyboard works, and color is never the only signal.
- A view that scrolls keeps its scrollbar in its right padding (`scrollbar-gutter: stable` and a right padding less
  `--iro-scrollbar-size`), so its content never shifts. iro-ui's `Sheet` does this itself.
- The built app loads only its own files and `data:` images. `pnpm dev` and `pnpm start` don't enforce that, so check
  anything new that loads in `pnpm smoke` or an installed build.

## Header, views and settings

- The header is the title bar and drags the window. A drag area swallows clicks, even through what lies on top of it, so
  anything clickable in the header must match the `no-drag` rule in `styles.css`.
- It follows `AppInfo.frame`: `custom` draws `WindowControls`, `overlay` (macOS) leaves room for the system's buttons,
  `native` is a plain header.
- `App.tsx` holds the workstation state and shares it through `WorkstationsContext`; settings come from `useSettings()`.
- Views stay mounted once opened and hide with `hidden`, so filters and scrolling survive. Keep a view's state in the
  view, not in module variables.
- Settings is tabs of cards, one component per section (`<Panel as="section" className="settings-section">`).

## How to add a view

1. Create `src/features/<view>/<View>View.tsx`.
2. Add it to `MAIN_VIEWS` (a tab) or `HEADER_VIEWS` (an icon button) in `src/app/views.ts`.
3. Give its data made-up answers in `fakeBridge.ts`.

## How to add a setting

1. Add the field in `electron/core/settings.ts`, with its default, its check and a test, and to `shared/types.ts`.
2. Add it to the made-up settings in `fakeBridge.ts`.
3. Add its row to the section it belongs to in `src/features/settings/`: `SwitchRow`, or `SettingRow` for another
   control. What it does goes in the row's own `hint`.
