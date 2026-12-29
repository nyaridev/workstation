# ADR-0032: One structure for `.workstation` files

**Status:** Accepted
**Date:** 2026-12-27

## Context

Files were read leniently: what the app didn't know was skipped. Plans were one flat list, where a track was a word on
each milestone and steps were optional, so most plans never got a structure: hundreds of milestones in one list, some
with their parts beside them (`P3.1` to `P3.34`). Nobody saw that a file was off, since a mistake only made something not show.

## Decision

- **A plan is a tree:** `tracks`, each with a description and its `milestones`, and a milestone's `steps`. The structure
  is written, not guessed from names.
- **Every fact has one place.** A milestone has `done` or `steps`, never both, so they can't disagree.
- **Only the documented structure is right** ([format](../workstation-file.md)). A missing or unknown field, a wrong type
  or an older form makes the file incorrect. Older forms aren't read or converted.
- **An incorrect file shows on its project:** "Config incorrect", with every problem and its place. The project keeps its
  place in the list with what can be read, but not its plan. The app never writes to such a file.
- **The app and `scan-projects.ps1` say the same,** tested on the same samples (`scan/format_samples.json`).

## Options considered

- **Read both forms:** nothing to convert, but two structures to support, and the flat one would stay the one in use.
- **Convert files when they're read:** the app would write to files nobody asked it to change, and guess at the tracks.
- **Skip what's wrong, as before:** no project ever looks broken, and no one finds out that it is.

## Consequences

- **Easier:** a mistake shows where it was made; plans can be long and still be scanned.
- **Harder:** every change to the format breaks the files written before it, so it needs a new major version and a word on
  what to change.
