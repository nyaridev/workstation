# ADR-0029: Installers and signed updates from GitHub

**Status:** Accepted
**Date:** 2026-12-25

## Context

The app ships for Windows, macOS and Linux from its public GitHub repo, and updates itself. It has no Windows or Apple
certificate, so nothing on the user's computer can tell a real installer from another one. Anyone who could write to the
releases could send every user a program of their own.

## Decision

- **A `v*` tag builds everything** (`release.yml`): a Windows wizard for one user, a universal Mac app, an AppImage and a
  `.deb`, into a draft release. Publishing the draft makes it the update.
- **The owner's key signs each release.** `release.json` lists the version and each installer's hash, and
  `release.json.sig` is its signature. The app checks both before it offers an update, and the download against that
  hash before it runs it. The key is the one the Tauri versions were signed with, kept outside the repo and as a GitHub
  secret, and used in a job that runs no dependency.
- **The user decides:** it checks at start and every 6 hours while "Check for updates" is on, and installs only on a
  click.
- **macOS opens the download page instead.** It replaces only apps signed with an Apple certificate.
- **2.0.0 is installed by hand.** Versions up to 1.0.1 look for another kind of release. The Windows installer removes
  them and keeps the settings.

## Options considered

- **Rune's own updater:** also signed, but in a format of its own, and on Windows it needs Rune's installer, which can't
  ask about starting with Windows or replace the Tauri versions. The app uses its HTTPS client and signature check.
- **Trust GitHub alone:** nothing to sign, and nothing left once an account or token leaks.
- **Buy certificates:** also removes the systems' warnings, for a yearly price. The signature check stays useful then.
- **Teach one last Tauri version to install 2.0.0:** saves one download, for a release nobody needs afterwards.

## Consequences

- **Easier:** one tag makes every installer, and a changed one is refused.
- **Harder:** losing the key strands every installed copy. Windows and macOS warn at the first install.
- **Later:** an Apple certificate would let the Mac app update itself.
