# Shared instructions

Read `AGENTS.md` on the direct path before working in any folder. Load only relevant rules and knowledge.
Discovery varies by runtime. List each task, rule and skill explicitly. Read existing legacy guidance when
working in an older project. Do not migrate unrelated projects.

| Location | Scope |
|---|---|
| `~/.agents/WORKSTATION.md` | Global practices and safeguards |
| `~/.agents/WRITING.md` | Commits, releases, user-facing text and docs |
| `AGENTS.md` | Essentials and task routing, under 200 lines |
| `.agents/rules/` | One topic per task area |
| `.agents/skills/<name>/SKILL.md` | Procedures, with `$ARGUMENTS` supplied by the request |
| `.agents/knowledge/kit/` | Shipped references |
| `.agents/knowledge/local/` | New private findings, outside the distribution |

Read existing notes directly under `.agents/knowledge/` as local findings too. For a topic, consult the shipped
reference and both local locations. Preserve differing observations with their scope and versions. Flag conflicts
before relying on them. Do not publish local notes automatically.

## Writing them

- **Only what an agent can't see for itself.** No folder tours, restated configs or steps it would take anyway.
- **Give the reason** with a rule that isn't obvious, so an agent can judge the case the rule didn't foresee.
- **Automate recurring risks.** Prefer reliable existing checks. Keep safety boundaries and judgment calls explicit.
- **Each rule lives once, at its own level.** Never repeat a parent's rule, copy a repo's rules into its home, or
  `@import` a subfolder's file into a parent's: imports load in every session below, and different repos' rules clash.
- **Keep an `AGENTS.md` under 200 lines.** Move what only some tasks need to `.agents/`, and add its row: the file, and
  when to read it.
- **Correct outdated guidance** within scope. Preserve local findings with their version and flag conflicting advice.

## Keeping it findable

`/new-project`, `/clone-project`, `/move-project` and `/promote` check these:

- **Every folder with its own instructions** has an `AGENTS.md`.
- **A game home, mod home, emulator home or suite** names every folder below it that has its own instructions, in
  backticks, in its `AGENTS.md` map (`Rules: AGENTS.md, .agents/rules/`). `scan-projects.ps1 -Details` prints `not listed` for
  one it misses.

## Changing the workstation's instructions

- Update the `AGENTS.md`, `.agents/`, `_meta/docs/where-things-go.md` and `_meta/templates/` files a change touches in
  the same task, also when the user corrects where something goes. Big changes get an ADR in `_meta/docs/adr/`. Say
  which files you changed.
