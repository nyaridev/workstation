# Main process and core

## Core (`electron/core/`)

- No Electron imports. Functions take plain paths (the data folder, a workstation's root) and return a value or throw an
  `Error` whose message the user can read as it is.
- Paths that reach the window are relative to the workstation, with forward slashes and a trailing slash
  (`games/roblox/fish-dive/`). Turn one back into a folder with `folderOf`, which refuses to leave the workstation or
  follow a link. Compare paths with `samePath`: each system has its own rules.
- Save JSON with `saveFile` (a temp file, renamed over the old one). A settings file that's missing or broken gives the
  defaults, and each field is checked on its own.
- The main thread also moves the window, and starting a program or a thread blocks it. A read over many files or repos
  goes in `reads-worker.ts`, called with `read()` from `main/reads.ts`.
- Tests sit beside their file and build fake workstations with `testing.ts`'s `tempFolder`.

### `.workstation` files

- `docs/workstation-file.md` is the format. `scan/registry.ts` is the only writer: documented key order, two-space
  indent, no path, unknown keys kept.
- One that doesn't parse is reported with its path and line, and never overwritten.

### Git

- Every run goes through `git.ts`'s `git()`, which never opens a console, never asks for a password in one nobody sees,
  and takes no locks while reading.
- Starting git costs about 30 ms on Windows: read what one run can give, never one run per number.
- Only `pull` changes a repo. Never fetch, merge, rebase, reset or check out. Long lists are read in pages.

## Main process (`electron/main/`)

- `commands.ts` stays thin: check the arguments, call one core function, return its result. Never trust a root, path or
  folder from the window as it comes: `listed`, `inside` and `pickedRoot` are for that.
- Anything outside the installed app (the start entry, updates) is skipped in a development run: `installed` in
  `config.ts`.
- `page.ts` holds the lockdown. A new permission, address or window needs a record in `docs/adr/`.

## How to add a command

1. Write the logic in `electron/core/`, with a test.
2. Add it to `Commands` in `shared/contract.ts`, with its types in `shared/types.ts`.
3. Add its handler and its argument check in `commands.ts`. Types stop at the window, so the check is what protects it.
4. Give it a made-up answer in `src/lib/fakeBridge.ts`. The window calls it as `backend.<name>()`.

## How to add a .workstation field

1. Add the key to `docs/workstation-file.md` (the Fields table and both examples) and
   `kit/_meta/templates/workstation-file/`.
2. Add it in `scan/registry.ts`, in the documented order, with a test, and to `shared/types.ts`.
3. Show it in `src/features/projects/`.
4. If agents must fill it, update the workstation's `.agents/rules/registry.md` and the kit's copy.

## How to add a project kind

1. Add its place to `scan/layout.ts` and its name to `shared/entry.ts`.
2. Add a folder for it to the fake workstation in `scan/scan.test.ts`.
3. Make the same change in the workstation's `_meta/scripts/scan-projects.ps1` and in `kit/`.
4. Put it in a group in `src/features/projects/filter.ts`; a new group gets its icon in `groupIcons.ts`.
