# ADR-0028: Runs in the background, one copy at a time

**Status:** Accepted
**Date:** 2026-12-25

## Context

Watching for changes is most useful while the app keeps running. It should be there after signing in, stay out of the
way, and never surprise anyone who doesn't want that.

## Decision

- **Closing hides the window to the tray,** unless "Close to tray" is off. The tray icon opens the window again; its
  menu quits. A hidden window stops drawing. On Windows that menu is a small window in the app's own look; macOS and
  Linux keep the system's, which is what people expect there.
- **One copy at a time:** starting the app again brings the running one forward. The taskbar button's menu on Windows works
  that way: each entry starts the app with what was picked, and the running copy does it.
- **"Start with Windows" is off until the user turns it on,** in Settings or on the installer's first page. Started that
  way, the app opens in the tray.
- **The setting wins over the system's entry.** An installed app puts back an entry that got lost, and never removes one
  on its own. A development run leaves it alone.
- **The installer doesn't make the entry.** It leaves the choice in a file in the app's data folder; the app takes it
  once, at its next start, and saves it as the setting.

## Options considered

- **Quit on close:** what a first-time user expects, but then nothing is watching.
- **Let the installer write the entry:** two owners of one setting, which drift apart.

## Consequences

- **Easier:** the list is current whenever the window opens.
- **Harder:** closing doesn't quit by default; Settings says how to.
