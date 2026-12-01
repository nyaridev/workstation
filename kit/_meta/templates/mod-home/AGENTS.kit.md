# AGENTS.md — {{Title}} mods

Mods for **{{Title}}**. This folder is a **mod home**: a plain folder, not a repo. Each mod is its own repo inside it.
Rules: `mods/CLAUDE.md`.

## The game

| | |
|---|---|
| Version tested | <!-- e.g. v0.7.9 --> |
| Engine | <!-- e.g. Unreal Engine 5.5 (Shipping build) --> |
| Mod loader | <!-- e.g. RE-UE4SS (experimental build) --> |
| Install path | <!-- `_game/<version>/`, or the Steam path --> |
| Known dumps | <!-- what's in `_sdk/` --> |

## Map

| Folder | What | In git? |
|---|---|---|
| `_game/` | Vanilla copies, one per version, read-only | no |
| `_sdk/` | Loader builds, dumps, headers, modding tools | no |
| `_saves/` | Save backups, by date | no |
| `_dump/` | What this home and its mods no longer use; the user empties it | no |
| <!-- `mod-name/` --> | <!-- what the mod does --> | yes (its own repo) |
