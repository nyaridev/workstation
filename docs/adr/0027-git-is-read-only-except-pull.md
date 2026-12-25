# ADR-0027: Git is read-only, except Pull

**Status:** Accepted
**Date:** 2026-12-25

## Context

The list shows each repo's branch, uncommitted, unpushed and missing commits, and a panel shows its changes and
history. The owner also wants to bring a repo up to date without opening a terminal. An app that changes repos on its
own, or leaves one half merged, would do more harm than good.

## Decision

- **The app runs the user's own `git`,** so it needs no library and uses their credentials. Without git, the list works
  without badges.
- **Reading takes no locks and never fetches.** "Behind" is as of the last fetch by the user or their tools.
- **Pull is the one change it makes:** `git pull --ff-only`, on a click, and only shown on a repo that's behind. Git
  refuses when local work would be overwritten or the branches have split, and the app shows git's reason.
- **Pull asks the remote first** and gives up after 8 seconds, so an unreachable one fails fast.
- **Long lists arrive in pages,** so a repo with hundreds of changes opens as fast as a small one.

## Options considered

- **Pull with merges or rebases:** can stop halfway with conflicts, which the app can't help with.
- **Fetch on a timer:** always current, but network traffic nobody asked for.
- **A git library:** no program to start for each repo, but its own bugs, credentials and gaps.

## Consequences

- **Easier:** nothing the app does can lose work in a repo.
- **Harder:** the user has to fetch to see that a repo is behind.
