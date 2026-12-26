# ADR-0024: Projects describe themselves, and workstations are added by hand

**Status:** Accepted
**Date:** 2026-12-25

## Context

The app needs to know which folders are projects and what each one is. One list for all of them drifts from the disk
every time a project moves, and can't travel with a repo. One person can also have several workstations, and several
people can share a PC.

## Decision

- **Each project has a `.workstation` file in its main folder** ([format](../workstation-file.md)). It holds no path:
  its place says where it is. A repo commits it; in someone else's repo, `.git/info/exclude` keeps it out.
- **The app finds them by walking** 4 folder levels below the root, 5 under `archive/`. That covers the deepest place a
  project sits (`frameworks/<suite>/<group>/<repo>/`) without reading whole repos, caches or asset trees.
- **Place rules** (`crates/workstation-core/src/scan/layout.rs`) say where projects belong, so a project folder without a file is
  flagged instead of missed. Nothing under `archive/` is flagged.
- **A file that can't be read is reported,** with its line, and never overwritten. Writing keeps the keys the app
  doesn't know.
- **A workstation is a folder with a `.workstation` holding `{ "version": 1 }`.** The list of them is the user's own, in
  the app's data folder, and changes only when the user adds or removes one. One is open at a time.

## Options considered

- **One registry file at the root:** a single file to read, but every move, clone and archive has to edit it too.
- **Find workstations automatically:** one click less, but the list would change on its own.
- **Walk the whole tree:** finds everything, slowly.

## Consequences

- **Easier:** moving, archiving and cloning need no bookkeeping; descriptions and milestones travel with the repo.
- **Harder:** a committed file is public in a public repo, so it never names a path on someone's PC.
- The workstation's own scanner (`scan-projects.ps1`) and the kit follow the same place rules: change them together.
