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

Apply these checks to each source and final target before moving, promoting, restoring or archiving a project.
For a single file, check the affected paths and repository only. Preserve originals from outside the workstation.

### Before writing

1. Resolve absolute paths, including existing ancestors and the planned child under its verified parent.
   Check permissions, case aliases, containment, available space and path length. Reject source/target
   overlap, existing targets, hidden collisions and links in either route. Never merge directory trees
   as a way to resolve a move collision.
2. Inventory hidden, ignored and ordinary entries by relative path, type and file size including Git data.
   Use metadata only for sensitive files. Never read credentials or enter protected stores. Walk without
   following links. Identify junctions, nested repos, linked worktrees, submodules and external Git storage.
   Stop on unresolved dependencies or incomplete coverage. A verified disposable linked cache may be
   excluded from a copy by agreement. Never follow it or omit source material.
3. For each repository use read-only Git checks, including `git --no-optional-locks status --porcelain=v2 --branch`.
   Record the root, branch or detached state, HEAD or unborn state, local refs, pending changes, sanitized
   remote identities and upstream differences. Check other local branches too. Missing or stale tracking
   information is unknown. Follow `.agents/rules/git-github.md` and get a decision on dirty, unpushed
   or uncertain work before proceeding. Never assume permission to clean, commit, push or switch.
4. Show the plan, size, exclusions, risks and expected checks. Honor prior approval covering those facts.
   Recheck paths and source stability immediately before writing. Pause on intervening changes.

### Transfer and verification

- Rename an unwatched internal folder on the same volume into an absent destination. On Windows,
  `[IO.Directory]::Move` avoids a recursive fallback. Never traverse a link.
- For imports, cross-volume transfers and watched folders, use the copy procedure in `/move-project`.
  Prefer pausing active writers with permission. Never treat a changing source as a verified copy.
  Preserve the source. If two indexed copies remain, report both paths and the incomplete transition.
  Agree which is authoritative before further edits. Only the user retires an original.
- Loose files, including individual places and saves, are copied. Use a dated, collision-free name for
  backups. Keep internal filenames unchanged when moving a whole project.
- Before any edits compare the included inventory and Git evidence to the baseline. Verify critical
  readable sources by hash where permitted. Account for all differences and recheck the original on a copy.
  On interruption or mismatch preserve all copies, identify the last verified step and stop changes
  to that project. Never overwrite partial output or repeat a completed operation blindly.

## Protected sources

Keep original folders read-only unless the user approves the specific edit. Configure local permission prompts too.
