# ADR-0026: An iro-ui window that feels native

**Status:** Accepted
**Date:** 2026-12-25

## Context

The window should look like the owner's other apps, behave like a desktop program, and stay easy to scan with sixty
projects in it.

## Decision

- **Every control and icon comes from iro-ui,** in its **clean** style. The app itself only lays them out, in iro-ui's own
  colors and sizes. What iro-ui lacks is added there first.
- **Light or dark follows the system,** unless Settings says otherwise. It's set for the whole window, so the
  system's title bar and menus match, and the first frame is already right.
- **The header is the title bar:** the name at the left, the tabs for Projects and Cleanup in the window's middle,
  Disk space, Settings and the window buttons at the right. The tabs are iro-ui's `Nav` ones with icons, as in the
  owner's other apps: they picked them over tabs without icons, in a tray or underlined. macOS keeps its own window
  buttons. "Use the system title bar" brings the system's frame back, for a machine where the custom one misbehaves; it
  applies at the next start, since a window gets its frame when it's made. A right click on the header opens the app's
  own menu in place of the system's.
- **A compact table, one line per project:** name, status, Git numbers, repo and size, under one row of headings. The
  description, the path and what's inside are in the name's tooltip. Under it goes a line per milestone being worked on,
  on the same columns. The owner picked this over cards, tiles, badges on each row and rows with the description on them.
- **A row's buttons show under the pointer or the keyboard focus,** before the size, so the numbers stand out at rest.
  Those that say something about the project (its plan is done, it's behind, its file is missing) always show.
- **Pinned projects have a card of their own at the top,** and leave their kind's. Pins are the user's, so they're in the
  app's settings and never in a `.workstation`, which others may share.
- **Settings is one page of cards.** Workstations are opened, added and removed only there, so the header stays clear.
- **On Windows the window has the look's own corners,** larger than the 8 px the system gives every window. So the
  window is transparent and the view rounds itself, with a hairline as its edge. The system draws nothing around it: its
  line and shadow follow a rectangle, and stay there while the window's effect plays. So the window has no shadow; the
  system keeps moving, snapping and resizing it, by a band inside its edge: it has no unseen border, which would leave a
  gap beside a snapped window. A shadow of the app's own needs a clear margin around the window, as
  UmeSync's has, which costs it maximizing and snapping. Rune can't
  sync a transparent window's drawing with its edge while it's dragged, which the owner accepted for the corners.
- **It opens, closes and minimizes with iro-ui's CRT,** a window effect that switches it on and off like an old
  television, where the window is
  transparent. With motion reduced in the system it fades. Closing and minimizing wait for it, under a second, and
  the system's own animation is off from minimizing until the window is back.
- **Notices share one strip under the header:** errors, then updates, then projects without a file.

## Options considered

- **Controls built by hand:** each needs its own keyboard and screen-reader work.
- **A style picker:** iro-ui has more styles, but each one has to be checked in every view. Clean is enough.
- **A workstation switcher in the header:** one click to switch, for something done rarely.

## Consequences

- **Easier:** a new look comes with an iro-ui update.
- **Harder:** an iro-ui update can move things, so check every view after one, in light and dark.
