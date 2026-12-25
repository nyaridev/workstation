# ADR-0023: The window gets one checked bridge

**Status:** Accepted
**Date:** 2026-12-25

## Context

In Electron, a page that gets Node can read and run anything the user can. Workstation shows text from many projects,
some of them other people's: descriptions, file names, diffs. A mistake in showing one of them must not become a way
to touch the disk.

## Decision

- **The window has no Node and no Electron.** It's sandboxed, shows only the app's own files over `app://workstation/`,
  loads nothing from the network, and opens no other page or window.
- **One bridge:** `window.workstation` can ask one of the commands in `shared/contract.ts` and listen to its events.
  Only `src/lib/backend.ts` uses it.
- **The main process trusts nothing it's asked** (`electron/main/commands.ts`): the call must come from the app's own
  page, with arguments of the right shape. A workstation must be in the saved list, a path must stay inside it, and a
  folder can be added or set up only after the user picked it in the system's dialog.
- **The program itself is closed** to running other code through it (`electronFuses` in `electron-builder.yml`).

## Options considered

- **A channel per command:** the same checks spread over thirty places, each easy to forget.
- **A validation library:** the arguments are texts, lists of texts and a few plain objects; small checks cover them.

## Consequences

- **Easier:** what the window can do is one list, checked in one place, and `pnpm smoke` tries the refusals.
- **Harder:** a new command is written down in three places: the contract, its handler and its check. The types make
  sure none is missing.
