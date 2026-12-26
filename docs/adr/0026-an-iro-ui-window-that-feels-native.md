# ADR-0026: An iro-ui window that feels native

**Status:** Accepted
**Date:** 2026-12-25

## Context

The window should look like the owner's other apps and behave like a desktop program, not a web page, and stay easy to
scan with sixty projects in it.

## Decision

- **Every control and icon comes from iro-ui,** in its **clean** style. The app's own CSS does layout only, from iro-ui's
  tokens. What iro-ui lacks is added there first.
- **Light or dark follows the system,** unless Settings says otherwise. The main process sets it for the whole window, so
  the system's title bar, menus and scrollbars match, and the first frame is already right.
- **The header is the title bar:** the name (Home), the view tabs once there are two views, Settings and the window
  buttons. macOS keeps its own window buttons. "Use the system title bar" brings the system's frame back, for a machine
  where the custom one misbehaves; it applies at the next start, since a window gets its frame when it's made.
- **One line per project,** in the same columns in every row: name, status, Git badges, remote. The description and the
  path are in the name's tooltip. The owner picked this over cards, tiles and a table.
- **Settings has tabs of cards.** Workstations are opened, added and removed only there, so the header stays clear.
- **Notices share one strip under the header:** errors, then updates, then projects without a file.

## Options considered

- **Hand-built controls with a utility CSS library:** each needs its own keyboard and screen-reader work.
- **A style picker:** iro-ui has more styles, but each one has to be checked in every view. Clean is enough.
- **A workstation switcher in the header:** one click to switch, for something done rarely.

## Consequences

- **Easier:** a new screen is a folder and a line in `src/app/views.ts`; a new look comes with an iro-ui update.
- **Harder:** an iro-ui update can move things, so check every view after one, in light and dark.
