@AGENTS.md

## Claude Code notes

- Every `CLAUDE.md` from the session folder up to here loads at start: this file, then the category's
  (`games/<engine>/CLAUDE.md`…), then the project's. Put each rule at the level it belongs to and never repeat a parent's.
  Rules in folders *below* the session folder don't load by themselves: `.claude/rules/instructions.md` says what to
  read before working there.
- Skills and `.claude/settings.json` load only in sessions started at the workstation root. Elsewhere, read
  `.claude/skills/<name>/SKILL.md` when a procedure applies.
- The guardrails live once, in the user settings (`~/.claude/settings.json`, merged from
  `_meta/templates/user-claude/settings.json`), so every session on this machine gets them: allow commits; ask before
  a push, a `gh repo` change, a `gh api` write or a delete (`Remove-Item`, `rm`…); deny `git clean`, `gh repo delete`
  and `gh api` DELETE. Project settings hold only what's specific to the project (the Godot ones allow `godot` and the
  asset sync script), never a guardrail. In a `game/` repo, rules that name paths on this machine go in
  `.claude/settings.local.json`, not the committed `settings.json`.
- After creating, cloning or moving a project, offer to switch the session into it (the desktop app's change-directory
  tool, or `/cd`).
- Game homes aren't repos. Open the session on the game home for design and asset work, or on the folder you code in
  for code with git features: `game/`, or `game/<folder>/` when that folder has its own `.claude/` (Roblox). The
  game's `CLAUDE.md` loads either way.
- Files that MCP servers and generators make go to the nearest `_inbox/`.
- The kit's scripts are for Windows: PowerShell 7 (`pwsh`) and `.bat` launchers. Use forward slashes in paths inside
  files. Run workspace scripts with `pwsh -NoProfile -File _meta/scripts/<script>.ps1`.
- **The Bash tool strips one level of backslashes** in heredocs and inline scripts (`'\\'` arrives as `'\'`, `"\n"`
  as a line break). Write anything with backslashes (escapes, Windows paths, JSON) with Write or Edit, or a script
  file.
- **Python on Windows writes CRLF and cp1252** by default. In edit scripts open files with `encoding="utf-8",
  newline=""` to read and `newline="\n"` to write (unless the repo uses CRLF), or use the Edit tool. Check scripted
  edits with `git diff --stat` and `file <path>` (Git Bash's `grep $'\r'` misses CRLF).
- **The Edit tool drops a trailing space** at the end of `new_string`: end a splice on a non-space character.
- **Don't open a PDF link in the built-in browser:** it pops a save dialog on the user's screen. Read an HTML version
  (ar5iv for arXiv, the abstract page) and ask before downloading a PDF.
- **Windowed test runs never show on the user's screen:** they steal focus. Run them hidden or headless.
