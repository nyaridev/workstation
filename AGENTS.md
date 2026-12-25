# AGENTS.md — Workstation

Guide for AI agents working in this repo. It covers only what's specific here.

## What this is

A desktop app (Electron + TypeScript + React, with iro-ui) that oversees one or more WORKSTATION folders: it lists every
project in them, reads each project's `.workstation` file (format and template: `docs/workstation-file.md`), filters
them by tags, and watches for projects being added, moved or removed. The app also carries a starter kit that sets up a
new WORKSTATION. Public: github.com/nyaridev/workstation.

If the user wants a workstation set up rather than the app built ("set up this workstation for me"), don't install
Node: ask which they mean, recommend the kit, and set it up with `setup-kit.ps1` (`README.md` → "The folder layout, or
the app?"). The new workstation's GitHub owners are the user's own, never this repo's `nyaridev`.

## Commands

| Command | What |
| --- | --- |
| `pnpm dev` | The UI alone in a browser at http://localhost:4420, on fake data. URL flags show other states (`?empty`, `?update`, `?mac`…): the header of `src/lib/fakeBridge.ts` lists them |
| `pnpm start` | The real app with hot reload (`start-dev.bat` does the same). Quit an installed Workstation first: only one runs at a time |
| `pnpm check` | Size and boundary checks, types, Biome and the tests; must pass before a task is done |
| `pnpm build`, then `pnpm smoke` | Builds the app and checks it from inside, hidden, on a made-up workstation. Run it after a change to `electron/` or `shared/` |
| `build.bat` | The Windows installer in `release\`; every system's installers come from a `v*` tag |
| `python -B scripts/check-kit.py`, `python -B scripts/test-kit.py` | The kit's checks, after a change to `kit/`, `setup-kit.ps1` or `docs/workstation-file.md` |

Windows opened by a test must not show on the user's screen: `pnpm smoke` starts the app in the tray. Before a release,
follow `.agents/skills/release/SKILL.md`; `docs/manual-check.md` covers what the tests can't.

## Architecture

The main process does every disk read and write; the window only shows what it's sent. Why things are the way they are:
`docs/adr/README.md`.

These rules don't load by themselves. Read the ones whose files you're about to change:

| Read `.agents/rules/architecture/` | Before changing |
| --- | --- |
| `overview.md` | anything, `kit/` included |
| `code-organization.md` | any source file |
| `backend.md` | `electron/**`, `shared/**` |
| `frontend.md` | `src/**`, `index.html`, `vite.config.ts` |
| `release.md` | `.github/**`, `electron-builder.yml`, `build/**`, `build.bat`, `scripts/sign-release.mjs` |
