# AGENTS.md — Workstation

Guide for AI agents (Claude Code, Cursor, Codex…) working in this repo. It covers only what's specific here.

## What this is

A desktop app (Tauri 2 + Rust + React, with iro-ui) that oversees one or more WORKSTATION folders: it lists every project in them,
reads each project's `.workstation` file (format and template: `docs/workstation-file.md`, ADR-0019), sorts
them by tags, and watches for projects being added, moved or removed. The built app also carries a starter kit that
sets up a new WORKSTATION. Public: github.com/nyaridev/workstation.

Stage: v1.0.0 released (M18 done). The window draws its own title bar and works like Scrappy's, closes to the tray and
can start with the system; installers for Windows, macOS and Linux come from GitHub Actions (ADR-0016). The app lists
a workstation's projects with search, tag, status and "has changes" filters, flags, git badges and "Open folder";
rescans on its own when projects or their `.workstation` files change; writes a `.workstation` for a project folder
without one and edits tags; shows milestones; sets up new workstations from the built-in kit (`kit/`). In `pnpm dev`,
`?update` fakes a newer release, `?empty` shows the first-run screen, `?broken` an unreadable `.workstation` and
`?mac` the macOS frame.

If the user wants a workstation set up rather than the app built ("set up this workstation for me"), don't install
Node or Rust: ask which they mean, recommend the kit, and set it up with `setup-kit.ps1` (`README.md` → "The folder
layout, or the app?"). `setup-kit.ps1` and `kit.rs` write the same files: change both together.
The new workstation's GitHub owners are the user's own, never this repo's `nyaridev`.

## Commands

| Command         | What                                                                                |
| --------------- | ----------------------------------------------------------------------------------- |
| `pnpm dev`      | The UI alone in a browser at http://localhost:4420                                  |
| `start-dev.bat` | The real app with hot reload                                                        |
| `pnpm check`    | Size and boundary checks + `tsc` + Biome + Vitest + `cargo test`; must pass before a task is done |
| `build.bat`     | The Windows installer in `release\`; every system's installers come from a `v*` tag |

Never run `cargo fmt`: the Rust has no rustfmt config and its long lines are kept by hand, so it would rewrite
untouched files. Format only the TypeScript (`pnpm exec biome check --write <paths>`).

Before a release, go through `docs/manual-check.md` in the real window: it covers what the tests can't. For a new
version or release, read `.agents/skills/release/SKILL.md` and follow it: the app updates itself from releases
(ADR-0014).

## Architecture

Rust does every disk read and write; React only shows what Rust sends it. Read `docs/adr/README.md` first: it has
the layout, the module table and the current milestone's steps.

These rules don't load by themselves. Read the ones whose files you're about to change:

| Read `.agents/rules/architecture/` | Before changing              |
| ---------------------------------- | ---------------------------- |
| `overview.md`                      | anything, `kit/` included    |
| `code-organization.md`             | `src/**`, `src-tauri/src/**` |
| `backend.md`                       | `src-tauri/**`               |
| `frontend.md`                      | `src/**`, `index.html`, `vite.config.ts` |
| `release.md`                       | `.github/**`, `src-tauri/tauri*.json`, `src-tauri/windows/**`, `src-tauri/icons/**`, `build.bat` |
