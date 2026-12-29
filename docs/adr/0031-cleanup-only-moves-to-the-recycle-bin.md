# ADR-0031: Cleanup only moves to the Recycle Bin

**Status:** Accepted
**Date:** 2026-12-27

## Context

Builds, dependencies, old worktrees and set-aside files fill most of a workstation's disk. The owner wants to see them
in one place, clear them, and change what's looked for. A wrong guess here costs someone their work.

## Decision

- **A list of rules finds them,** in `cleanup/rules.rs`. A name alone isn't proof (`target` and `build` are also what
  people call their own folders), so a rule names the file its tool leaves beside it, or a mark inside. Names are
  matched with their capitals.
- **The user's list is what differs from the app's:** rules turned on or off, and names of their own. So a rule added
  later reaches everyone.
- **Git has the last word.** What a repo tracks is never listed. A worktree with uncommitted changes, loose commits or a
  lock says so, and so does a folder with a repo inside. A card's tick leaves those out.
- **Nothing is ticked at first, nothing goes without a yes, and it goes to the Recycle Bin.** The app never deletes. One
  that's too large for the bin stays, and the app says why.
- **What may be in use starts off:** built programs and logs. Installed tools (`_toolchains/`) and what's inside an
  installed Python environment are never searched.

## Options considered

- **Only show them:** nothing to go wrong, but the clearing is the tedious part.
- **Delete for good:** frees the space at once, and can't be undone.
- **Run each tool's own clean command:** exact, but slow, different everywhere, and it can't clear worktrees or `_dump/`.

## Consequences

- **Easier:** a wrong tick can be taken back.
- **Harder:** the space is free only once the user empties the bin, and a full bin drops its oldest items for good.
