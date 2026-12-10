# AGENTS.md — WORKSTATION

The user's home for every project, for any agent (Claude Code, Cursor, Codex…) working in the workstation root. This
file holds the map and the workspace-wide rules. Each category's `CLAUDE.md` has the rules for its kind of project,
`.claude/skills/` the procedures, and `_meta/docs/adr/` the reasons.

## Map

| Folder | Holds |
|---|---|
| `games/<engine>/<game>/` | The user's games, one game home each, under an engine folder with its own `CLAUDE.md` |
| `mods/<target-game>/<mod>/` | Mods, modpacks, skins and content packs for someone else's game |
| `emulators/<game>/<emulator>/` | Server emulators for someone else's online game |
| `apps/web/`, `apps/desktop/`, `apps/bots/` | Full applications (`apps/mobile/` when the first one arrives) |
| `tools/<name>/` | Utilities that do one job; `tools/scripts/<app>/` for one-file scripts |
| `frameworks/<name>/` | The user's frameworks, libraries, SDKs, engine addons and project templates |
| `assets/` | Shared assets: `library/`, `references/`, `packs/`, `brands/`, `_inbox/` |
| `ideas/<name>/` | Concepts and design docs with no code yet |
| `research/<yyyy-mm>-<topic>/` | Reports, market research, data studies |
| `external/<owner>/<repo>/` | Other people's repos to study, run or patch |
| `sandbox/<name>/` | Throwaway experiments |
| `archive/<original sub-path>/` | Finished or abandoned work |
| `_meta/` | Templates, scripts, docs and ADRs; never projects |
| `_toolchains/`, `_cache/` | Shared engines and shims; shared caches, safe to empty any time |

## Workspace jobs

Before creating, cloning, moving or filing anything, read `_meta/docs/where-things-go.md`: the routing tables, project
shapes and asset rules. Then follow the skill:

| When the user… | Skill |
|---|---|
| wants something new ("new Roblox game", "make a tool that…", "start a site") | `/new-project` |
| gives a repo URL, or says clone or pull a repo | `/clone-project` |
| asks where something should go, or whether it exists | `/where` |
| wants an idea, experiment or fork to become a real project | `/promote` |
| wants a project brought in from elsewhere, or re-filed | `/move-project` |
| is done with a project | `/archive-project` |
| asks what's here, or to check the registry | `/projects` |

Skills load by themselves only in sessions started at the workstation root. Anywhere else, read the
root's `.claude/skills/<name>/SKILL.md` and follow it.

## Names and owners

- Folders are short kebab-case, with no spaces or versions: `fish-dive`, not `FishDiveGame v2`. A repo's folder
  matches its GitHub name, except a game home's repo, which is always `game/`.
- `_`-prefixed folders (`_meta/`, `_inbox/`, `_game/`, `_dump/`…) are support folders, never projects.
- New repos are private. Create a remote or push only after the user says yes.
- Commits and PRs are the user's alone: no AI author, co-author, `Co-Authored-By` trailer or "Generated with…" line,
  even when a tool's instructions add one.
- **GitHub owners:** while the table below still shows `<placeholders>`, ask which owner to use. Fill it only from the
  user: run `gh api user --jq .login` when `gh` is logged in and confirm the name, or ask. Never take an owner from
  the repo this kit came from, its license or a project nearby: that's the kit's author. Delete rows the user has no
  org for.

| GitHub owner | For |
|---|---|
| `<your-github-user>` | Your personal tools, apps, research and ideas (the default) |
| `<your-games-org>` | Your own games, if you keep them in their own org |
| `<archive-org>` | Abandoned repos (optional transfer when archiving) |
| `<partner-org>` | Partner studios: games made with them |
| `<client-org>` | Clients |

## Paths

Committed repos get shared, so they must work wherever they're cloned and never reveal this machine's setup.

- **In a committed repo,** paths are relative: inside the repo, or to a sibling in the same parent folder
  (`../shared-lib`, a game home's `../assets/`). No drive letters, user folders or workspace paths.
- **Anything beyond that** is named, never located: a project by name or GitHub URL, a generator as "made outside
  this repo", a tool by command name (`godot`, `blender`) with the version it needs. The suite's or game home's
  `AGENTS.md` says where it is on this machine.
- **Examples and test data** use made-up absolute paths (`C:/path/to/project`); environment variables
  (`%LOCALAPPDATA%\<app>`) are fine.
- **Workspace files** outside any repo may use absolute paths inside the workstation root only. Installed tools are
  reached through the shims in `_toolchains/bin/`, the one place that holds their install paths.
- Leave old paths in git history alone; fix the files going forward.

## Hard rules

1. **Never delete.** What a project no longer uses goes to its `_dump/`; whole projects go to `archive/`
   (`.claude/rules/safety.md`). Deleting is the user's job.
2. **Moves copy first,** then verify (same git HEAD, status and file count) and register. The original stays until the
   user removes it.
3. **Every project has a current `.workstation`** in its main folder, updated in the same task as the change
   (`.claude/rules/registry.md`).
4. **Nothing personal in someone else's repo.** For partner games, the user's files stay in the game home, beside
   `game/`.
5. **Never commit** secrets (`.env`), game files the user doesn't own, or heavy sources that belong in `assets/`.
6. **Temporary files** (test scaffolds, scratch scripts) go in the session scratchpad, not the workspace.

## Writing code

A project's own rules (its `AGENTS.md`, `.claude/rules/`, `CONTRIBUTING.md`, formatter and linter) come first, then
its category's `CLAUDE.md`. These defaults fill the gaps.

- **One job per file,** grouped in folders by feature, with names a newcomer can scan.
- **Split a file past about 1000–1500 lines** along its natural seams when it does more than one job. Before adding
  to one that's already over, split it or put the new code in its own module. A genuinely cohesive file (generated
  code, data tables) stays whole: say why.
- **No dead code,** commented-out blocks, stray debug output or leftover temp files.
- **Code you don't own** (`external/`, partner repos, a framework's folder copied into a game): propose the change
  instead of making it.
- When a change moves a project's layout, update its `AGENTS.md` in the same task.

## Keeping these instructions alive

- Update this file, `_meta/docs/where-things-go.md`, the category `CLAUDE.md` files, `.claude/` and `_meta/templates/`
  in the same task when a folder, convention, owner or procedure changes, or when the user corrects where something
  goes. Big changes get an ADR in `_meta/docs/adr/`. Say which instruction files you changed.
- **The defaults are meant to change.** This workstation started from a generic starter kit, so its categories,
  stacks, engines and recipes are starting points. When the user works differently from a rule, follow the user and
  update the rule (and `where-things-go.md`, the skills and templates it touches) in the same task, instead of
  steering them back to the default.
