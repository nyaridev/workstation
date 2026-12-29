# .workstation

Every project describes itself in a `.workstation` file in its main folder: JSON, with no extension. People, agents
and the Workstation app all read and write it. A project's path is where its file is, so the file never names one.

The workstation root has a `.workstation` too, holding only `{ "version": 1 }`: it marks the folder as a workstation.

## Where it goes

- **A repo** (an app, a tool, a framework, a suite's repo): at the repo's root, committed with it.
- **A home** (game, mod or emulator home) and a **suite**: in the home's or suite's folder, never in the repo inside
  (`game/`). So a partner's repo never gets one.
- **A plain folder** (research, an idea, an asset pack): in that folder.
- **Someone else's repo** (`external/`), or a **template repo** other repos are made from: at its root, but kept out
  of git (add `.workstation` to the repo's `.git/info/exclude`), so it never lands in someone else's history or in
  every repo made from the template.
- Sandbox experiments, library asset sets and one-file scripts get none.

The app finds files up to **4 folder levels below the root** (5 under `archive/`): the deepest place a project sits
is a suite repo in a group, `frameworks/<suite>/<group>/<repo>/`. It doesn't look inside `_`-prefixed support
folders, dependency and build folders, or git repos (a repo's file is at its root).

## File

```json
{
  "name": "Fish Dive",
  "kind": "game",
  "stack": ["Roblox", "Rojo"],
  "owner": "my-games",
  "status": "prototyping",
  "description": "Roblox diving simulator: dive deeper, catch rarer fish, upgrade your gear.",
  "tags": ["roblox", "simulator"],
  "notes": "Started from the Roblox recipe with Rojo 7."
}
```

## Fields

| Field | Required | What |
| --- | --- | --- |
| `name` | yes | Display name: `Fish Dive` |
| `kind` | yes | `game` · `mod` · `emulator` · `app` · `tool` · `framework` · `suite` · `asset-pack` · `research` · `idea` · `external` |
| `stack` | yes | Short list of what it's built with: `["Tauri", "React"]`, `["Godot 4.7", "GDScript"]`. `[]` when there's nothing to name |
| `owner` | yes | GitHub owner of the main repo, `"local"` if it has no remote, `null` for plain folders |
| `status` | yes | Where it stands (below) |
| `description` | yes | One sentence: what it is. No history, no setup details |
| `tags` | yes | What to sort and filter by (below). `[]` is fine |
| `notes` | no | One line: partner or client, why it was cloned, setup history, gotchas. No paths to this PC: the file is committed |
| `tracks` | no | The plan: tracks, their milestones and the milestones' steps (below) |

## Statuses

| Status | For |
| --- | --- |
| `concept` | An idea, nothing planned yet (new ideas start here) |
| `planning` | Designing what to build |
| `researching` | A study in progress (new research starts here) |
| `prototyping` | Building a first version (new projects start here) |
| `in-development` | Being built for real |
| `released` | Shipped: people use it |
| `maintained` | Shipped and still looked after, nothing big planned |
| `complete` | Finished work that doesn't ship: a study, a document, an asset set |
| `on-hold` | Paused |

## Tags

Lowercase kebab-case (`co-op`, `game-design`), as many as help. Reuse a tag that already exists before making a new
one; the app lists every tag in use. Starter list:

| Group | Tags |
| --- | --- |
| Platform | `roblox`, `godot`, `rust`, `web`, `desktop`, `steam` |
| Genre | `simulator`, `incremental`, `horror`, `survival`, `voxel`, `mmorpg`, `battlegrounds` |
| Play | `multiplayer`, `co-op`, `pvp` |
| Who | `partner`, `client`, `public` |
| Topic | `ai`, `agents`, `wiki`, `asset-pipeline`, `game-design`, `monetization`, `editor`, `mcp` |
| Family | one tag per framework or suite you build on, `workstation` |

## Tracks

A project with planned work keeps its plan in `tracks`. Describe the tracks first, then each track's milestones, then the
steps of the bigger ones:

```json
"tracks": [
  {
    "name": "Server",
    "description": "What players connect to: accounts, maps and combat.",
    "milestones": [
      { "name": "M1 Login server", "done": true, "description": "Accounts, sessions and the handshake." },
      {
        "name": "M2 World server",
        "description": "Maps, movement and NPCs.",
        "steps": [
          { "name": "M2a Maps", "done": true },
          { "name": "M2b Movement", "done": false, "description": "Walking, jumping and ladders." }
        ]
      }
    ]
  },
  {
    "name": "Rewrite",
    "description": "The game itself, on a new engine.",
    "milestones": [
      { "name": "R1 Asset loader", "done": false, "description": "Reads the original game's archives." }
    ]
  }
]
```

| In a | Key | Required | What |
| --- | --- | --- | --- |
| track | `name` | yes | One line of work: `Server`. No two the same |
| | `description` | yes | One sentence on what it covers |
| | `milestones` | yes | At least one, in order |
| milestone | `name` | yes | Short, with its number first: `M3 Batch rename`. No two the same in a track |
| | `description` | no | One short line on what it covers |
| | `done` | without `steps` | `true` once it's finished, `false` until then |
| | `steps` | without `done` | The pieces it's split into, at least one, in order |
| step | `name` | yes | The milestone's number and a letter: `M2a Maps`. No two the same in a milestone |
| | `description` | no | One short line on what it covers |
| | `done` | yes | `true` once it's finished, `false` until then |

- **Order is the plan.** A track's first milestone not done is the one being worked on, and in it the first step not
  done. The app shows it under the project's row with a bar, and the whole plan in a side panel with a tab per track.
- **A milestone has `done` or `steps`, never both.** With steps, it's done when they all are. Bars count steps in place of
  their milestone.
- **Several tracks** are for work that goes on side by side, each with its own number prefix (`M1`, `R1`) so names stay
  clear. One plan is one track.
- Most projects have no plan: leave the key out rather than writing `[]`.

## Rules

- **One file per project.** Keys in the order above, two-space indent, UTF-8, a newline at the end.
- Game homes, mod homes and emulator homes get one file, in the home. Suites get one for the suite and one per repo.
- **Moving or archiving a project moves its file with it.** Nothing else to update. The app shows archived folders
  in its Archive group and never flags them.
- **Only what's here.** A missing field, one this page doesn't have, a wrong type or an older form makes the file
  incorrect: the app shows "Config incorrect" on the project, with every problem and its place, and leaves out its plan.
  It never writes to such a file. `scan-projects.ps1` reports the same.

## New file

`_meta/templates/workstation-file/` holds this, with `{{Title}}` and `{{Owner}}` filled when it's applied as a
template. Fill in the rest:

```json
{
  "name": "",
  "kind": "",
  "stack": [],
  "owner": "local",
  "status": "prototyping",
  "description": "",
  "tags": []
}
```
