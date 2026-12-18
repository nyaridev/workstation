# Instructions: where they live, what loads, how to write them

Every agent reads plain Markdown, so instructions live in `AGENTS.md` files and `.agents/` folders, never in one
harness's own format. Projects that still have a `CLAUDE.md` or `.claude/` keep working as they are; move one over only
when the user asks.

| Where | Holds |
|---|---|
| `AGENTS.md` | What every task in that folder needs, and a table of what else to read and when |
| `.agents/rules/` | Rules only some tasks need, one topic per file |
| `.agents/knowledge/` | Facts and how-tos: engine quirks, tool limits, recipes. Made with the first thing to store |
| `.agents/skills/<name>/SKILL.md` | Step-by-step procedures |
| `~/.agents/WORKSTATION.md` | The user's rules for every session on this machine. `~/.claude/CLAUDE.md` only imports it and the next one |
| `~/.agents/WRITING.md` | How to write commits, releases, text users read, and docs |

## What loads by itself

- **`AGENTS.md`:** Claude Code loads the one in the session folder and every one above it, and a subfolder's after
  reading a file there. Codex loads them from the repo's root down to the session folder, so in a game's repo it
  doesn't see the workstation's.
- **`.agents/rules/` and `.agents/knowledge/`:** never. A file that no `AGENTS.md` lists is never read.
- **Workspace skills:** linked into `~/.claude/skills/` and `~/.agents/skills/`, so they work in every session. A new
  one needs its links: run the command in `README.md` → Set up a machine.
- **A project's own `.agents/skills/`:** Claude Code doesn't look there, so the project's `AGENTS.md` lists each skill
  with when to use it.

## Before working in a subfolder

Before editing in a folder below the session folder that has its own instructions (`game/` and `game/<folder>/` in a
game home, each repo in a mod home, emulator home or suite):

1. Read its `AGENTS.md`, or its `CLAUDE.md` and what that imports.
2. Read the files in its `.agents/` (or `.claude/rules/`) that cover what you'll change. When unsure, read them all.
3. When its skills folder has a skill for the task, read that `SKILL.md` and follow it.
4. Do the same for every level between the session folder and the files.

For long code work in one repo, suggest opening the session on that repo instead.

## Writing them

- **Only what an agent can't see for itself.** No folder tours, restated configs or steps it would take anyway.
- **Give the reason** with a rule that isn't obvious, so an agent can judge the case the rule didn't foresee.
- **A check beats a sentence.** What a linter, test or permission can enforce goes there instead.
- **Each rule lives once, at its own level.** Never repeat a parent's rule, copy a repo's rules into its home, or
  `@import` a subfolder's file into a parent's: imports load in every session below, and different repos' rules clash.
- **Keep an `AGENTS.md` under 200 lines.** Move what only some tasks need to `.agents/`, and add its row: the file, and
  when to read it.
- **Remove what's outdated** when you notice it: a workaround for a fixed bug, a path that moved.

## Keeping it findable

`/new-project`, `/clone-project`, `/move-project` and `/promote` check these:

- **Every folder with its own instructions** has an `AGENTS.md`.
- **A game home, mod home, emulator home or suite** names every folder below it that has its own instructions, in
  backticks, in its `AGENTS.md` map (`Rules: AGENTS.md, .agents/rules/`). `scan-projects.ps1` prints `not listed` for
  one it misses.

## Harness config

Only what a harness can't read anywhere else goes in its own folder, such as `.claude/launch.json` (the dev server
Claude Code previews).

- **The guardrails live once, in `~/.claude/settings.json`** (merged from
  `_meta/templates/user-home/.claude/settings.json`), so every Claude Code session on this machine gets them: ask before
  a push, a delete, a GitHub write or a git command that throws work away; deny force-pushes, `git clean`, `gh repo
  delete`, `gh api` DELETE, Roblox Studio's `upload_image`, and reading keys and `.env` files (not `.env.example` or
  `.env.test`). Auto mode checks the rest. Add no allow rules: they skip its check.
- **The same file sets `claude-md-and-agents-md`.** Without it, one project's `CLAUDE.md` turns off every `AGENTS.md`
  above it. Claude Code needs to be 2.1.277 or newer.
- **MCP servers** for one kind of project are set in the user config for that folder, not in per-folder copies.

## Changing the workstation's instructions

- Update the `AGENTS.md`, `.agents/`, `_meta/docs/where-things-go.md` and `_meta/templates/` files a change touches in
  the same task, also when the user corrects where something goes. Big changes get an ADR in `_meta/docs/adr/`. Say
  which files you changed.
