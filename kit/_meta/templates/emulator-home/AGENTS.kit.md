# AGENTS.md — {{Title}} emulators

Server emulators for **{{Title}}**. This folder is an **emulator home**: a plain folder, not a repo. Each emulator is
its own repo inside it. Rules: `emulators/AGENTS.md`.

## The game

| | |
|---|---|
| Client version tested | <!-- e.g. 0.9.3.3171 --> |
| Client copy | <!-- `_game/<version>/`, or the install path --> |
| Protocol | <!-- transport, cipher, packet format, where it's documented --> |
| Reference data | <!-- repos in `_external/` (or `external/`) with maps, items, configs --> |

## Map

| Folder | What | In git? |
|---|---|---|
| `_game/` | Client copies, one per version, read-only | no |
| `_sdk/` | Packet logs, notes, tools | no |
| `_dump/` | What this home and its emulators no longer use; the user empties it | no |
| `_external/<owner>/<repo>/` | Other people's repos this home reads (`external/AGENTS.md` rules) | their own repos |
| <!-- `emulator-name/` --> | <!-- what it runs. Rules: its `AGENTS.md`, `.agents/rules/` if it has one --> | yes (its own repo) |

Add a row for each emulator repo. A session opened here doesn't load a repo's rules by itself: read the ones its row
names before editing there.
