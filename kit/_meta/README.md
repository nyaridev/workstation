# _meta/

- This folder holds the workstation's machinery: templates, scripts, routing docs and decisions, never projects.
- The skills run its scripts and read its docs, so you rarely open them by hand.

Example: for a new Godot game, `/new-project` applies the `game-home`, `game-godot` and `godot-project` templates
with `scripts/new-from-template.ps1`, and `scripts/scan-projects.ps1` then checks the game's new `.workstation`.

| Path | What |
|---|---|
| `templates/` | Project templates (`templates/README.md` lists them) |
| `scripts/new-from-template.ps1` | Applies templates to a new folder; used by `/new-project` |
| `scripts/scan-projects.ps1` | Lists projects and checks each one's `.workstation`; used by `/projects` |
| `scripts/sync-kit.py` | Preview upgrades and preserve local findings (`docs/sync.md`) |
| `scripts/block-pasted-code.py` | Claude Code hook: rejects pasted code, file contents and chained deletions before they stop for approval |
| `docs/where-things-go.md` | Where each kind of project and asset goes |
| `docs/workstation-file.md` | The `.workstation` format, template and tag list |
