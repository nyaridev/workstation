# Safety

## Deleting

- **Agents delete nothing:** not projects, assets, saves, sandbox folders, or originals after a move. Say what can be
  removed, and let the user remove it.
- **What a project no longer uses moves to its `_dump/`,** at the same path inside it (`src/old.ts` →
  `_dump/src/old.ts`), using a unique suffix on collision. Code cut from inside a file is an ordinary edit. The user empties
  it.
  - Keep discarded files in `_dump/` in its main folder, beside its `.workstation`; create it on first use.
  - It never goes in git: a repo lists `/_dump/` in `.gitignore`, or in `.git/info/exclude` when the user doesn't own
    the repo. A game home's `_dump/` sits beside `game/`, outside the repo.
  - When a test runner or linter would pick it up, exclude it in that tool's config.
  - Whole projects go to `archive/`, temporary files to the session scratchpad, and game-data dumps (mods, emulators)
    stay in `_sdk/`.
- **Commands for the user match their OS and shell,** in a code block tagged with it. Check the OS first (the
  environment info, `$PSVersionTable` or `uname`). To remove a folder:
  - **Windows:** PowerShell, even when Git Bash is installed: `Remove-Item -LiteralPath "<path>" -Recurse -Force`.
  - **macOS and Linux:** `rm -rf "<path>"` in bash or zsh.

## Moving

Check for links, target collisions, uncommitted changes and unpushed work before every move. Stop on uncertainty.

- **Within the workstation** (archive, promote, re-file), `Move-Item` renames on the same drive. If a running app
  watches the folder (a dev server, a desktop app), copy instead and let the user remove the old one.
- **Links:** `Move-Item` can walk into a junction or symlink and move the files it points to. Before moving a folder,
  look for links inside it (`Get-ChildItem -Recurse -Attributes ReparsePoint`); if there are any, rename it with
  `[IO.Directory]::Move` or leave it in place. pnpm stores keep junctions to projects.
- **From outside the workstation,** a project is always copied: verify it, reinstall what was skipped, then register.
  `/move-project` has the robocopy command.
- **Roblox places and saves** are copied, never moved, and keep their original name plus a date.
- **Long paths:** keep folder names short, and set `git config core.longpaths true` in repos that need it.

## Read-only places

- **Folders projects come from** change only when the user asks. To make edits there ask first, add them to the user
  settings, `~/.claude/settings.json` (`Edit(//d/Old/**)` under `ask`).
