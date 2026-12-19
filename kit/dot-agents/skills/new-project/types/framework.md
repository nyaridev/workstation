# Framework or suite

## Single repo → `frameworks/<name>/`

1. Scaffold it:
   `new-from-template.ps1 -Template repo-base -Destination frameworks/<name> -Name <name> -Title "<Title>" -Owner <owner>`
2. Add the language's package setup:

   | Language | Setup |
   |---|---|
   | Luau | Rojo `default.project.json` + `rokit.toml` |
   | TypeScript | `pnpm init` |
   | Python | `uv init --lib` |
   | Godot addon | `addons/<name>/plugin.cfg` |
3. Add a `CHANGELOG.md`. Leave tags for the first release.

## Suite → `frameworks/<suite>/`

For several repos released together:

1. Create the suite's `AGENTS.md` and `README.md` in a plain folder (no git):
   `new-from-template.ps1 -Template suite -Destination frameworks/<suite> -Name <suite> -Title "<Title>"`
2. Apply the single-repo steps at `frameworks/<suite>/<repo>/` for each member.
3. Keep the suite's repo table current, with each repo's rules (its `AGENTS.md`, plus `.agents/rules/` and
   `.agents/skills/` if it has them).

## A new repo in an existing suite


- Create it as a single repo at `frameworks/<suite>/<repo>/`.
- Its planned publisher is the suite's org.
- Add a row for it in the suite's `AGENTS.md`, and include it in shared registration.
