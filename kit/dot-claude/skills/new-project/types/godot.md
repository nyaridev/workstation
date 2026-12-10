# Godot game

- **Game home:** `games/godot/<name>/`.
- **Repo and Godot project:** `game/`.
- **Engine:** the version in `games/godot/CLAUDE.md` → Engine (the kit's default is 4.7). `godot` (the shim in
  `_toolchains/bin/`, on PATH) runs it.

0. **The engine folder,** if this is the first Godot game (`games/godot/` doesn't exist yet):
   `new-from-template.ps1 -Template engine-godot -Destination games/godot -Name godot -Engine "Godot 4.7"`.
1. **Scaffold.** From the workstation root:
   `new-from-template.ps1 -Template game-home,game-godot,godot-project -Destination games/godot/<name> -Name <name> -Title "<Title>" -Owner <owner> -Engine "Godot <version>"`
   - This writes the game home: `AGENTS.md` with the commands, `CLAUDE.md`, `docs/`, `assets/`, `builds/CHANGELOG.md`.
   - It also writes `game/`: `project.godot` (Forward+, Jolt, version 0.0.1), `src/main/main.tscn`, `assets/`,
     `icon.svg`, `.gitignore` and `.gitattributes`.
2. **Ask about the look** if it matters: renderer (`Forward Plus` / `Mobile` / `GL Compatibility`) and 2D or 3D.
   - For 2D pixel art, add `textures/canvas_textures/default_texture_filter=0` under `[rendering]` in `project.godot`.
3. **Import once**, headless, to generate `.godot/` and the `.uid` files:
   `godot --headless --path games/godot/<name>/game --import`. It must finish without errors.
4. **Commit:** `git init` in `game/`, then commit, including the generated `*.uid` and `*.import` files.
5. **Next:** open the editor with `godot --path game -e` from the game home. To export builds, add a "Windows Desktop"
   preset in the editor, which installs the export templates the first time.

**A different Godot version:** put it in `_toolchains/godot/<version>/` first (see `_toolchains/README.md`). Then pass
`-Engine "Godot <version>"` and fix `config/features` and the commands in the game's `AGENTS.md`.
