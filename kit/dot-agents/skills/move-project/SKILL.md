---
name: move-project
description: Bring an existing project into the workstation from another folder or drive, or re-file one between categories. Copies a project from outside and leaves the original, moves one that's already inside, then fixes hard-coded paths and registers it. Use when the user says move, migrate, bring in, import or re-file a project.
argument-hint: "<source path or project name> [target path]"
---

# Move a project in

**Re-filing one that's already in the workstation?** Do steps 1–3, move it as `.agents/rules/safety.md` → Moving says,
then do steps 6 and 8.

1. **Source and target.** Route the project with `AGENTS.md` and `_meta/docs/where-things-go.md`, and work out how
   its pieces split: repo → `game/`, art and sound sources → `assets/`, place saves → `saves/`, and so on.
2. **Inspect** every repo inside the project:
   - Run `git status --short`, and check for unpushed commits with `git log @{u}..` when there's an upstream.
   - If anything is dirty or unpushed, tell the user and ask before going on.
   - Note the size: `Get-ChildItem -Recurse -File | Measure-Object Length -Sum`.
3. **Confirm once:** the piece-by-piece plan, the size, and (from outside) that the original stays untouched.
4. **Copy.**
   - For a game home, create the home first:
     `new-from-template.ps1 -Template game-home,game-<engine> -Destination <home> -Name <name>`. If the project already
     has its own `AGENTS.md` or `CLAUDE.md` at its root, merge it into the templated `AGENTS.md`.
   - Check the destination is new or contains only the planned scaffold. Stop on collisions. Inventory hidden
     files and links first. Stop for linked worktrees, submodules or unclassified links. Never follow links.
   - On Windows use `robocopy "<src>" "<dst>" /E /XJ /SL /XC /XN /XO /COPY:DAT /DCOPY:DAT /R:1 /W:1`
     with `/XD` only for confirmed disposable outputs. Investigate extras and mismatches, stop on failures.
     Elsewhere copy without dereferencing links or overwriting anything.
   - Loose files (`*.rbxl` saves, `.jsx` scripts) are copied, never moved.
5. **Verify:**
   - each repo's `git rev-parse HEAD` matches the original;
   - `git status --short` matches;
   - compare the relative paths and sizes of all included files. Verify important source files by hash
     when permitted. Account for every skipped file and report anything unverified.
6. **Fix hard-coded paths.** Search the copy for its old location (both slash styles) in
   its agent files (`AGENTS.md`, `.agents/`, `CLAUDE.md`, `.claude/`), configs and scripts.
   - Replace them with the new paths. Inside a repo, follow `AGENTS.md` → Paths: paths become relative, and tool
     paths (a Godot exe…) become the tool's command name (`godot`), served by the `_toolchains/bin/` shims.
   - Show the changes, and commit them inside a repo only if the user agrees.
   - In a game home, mod home, emulator home or suite, list every folder below it with its own
     instructions in the home's `AGENTS.md` map (`.agents/rules/instructions.md` → Keeping it findable).
     `scan-projects.ps1` must print no `not listed` line for it.
7. **Rebuild** what was skipped, if the user wants: `pnpm install`, `uv sync`, `rokit install`, a Godot import.
8. **Its `.workstation`** (`.agents/rules/registry.md`): write one in the project's main folder if it has none, with
   where it came from in `notes` (by name, never a path).
9. **The original stays.** Report verification and any omissions. The user decides what to retain.
