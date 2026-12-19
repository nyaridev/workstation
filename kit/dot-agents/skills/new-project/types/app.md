# Web, desktop or bot app

- **Path:** `apps/web/<name>/`, `apps/desktop/<name>/` or `apps/bots/<name>/`. The folder is the repo.
- **Stack and conventions:** `apps/AGENTS.md`.

1. Review the generator source, version and options before execution. Use the approved version.
   Run generators that create `<name>/` from its parent. Run in-place initializers inside the new folder.

   | Kind | Command |
   |---|---|
   | Web (React) | `pnpm create vite@<version> <name> --template react-ts` |
   | Desktop (Tauri 2) | `pnpm create tauri-app@<version> <name> --template react-ts --manager pnpm` |
   | Bot or service | `pnpm init` inside the new Node app, or adapt `types/tool.md` at the app path |
   | Anything else the user asked for | its own generator |
2. **Add the workspace files** on top without overwriting the generator's:
   `new-from-template.ps1 -Template repo-base -Destination <path> -Name <name> -Title "<Title>" -Owner <owner> -Merge`
   - `-Merge` skips files that already exist, so the generator's `.gitignore` and `README.md` stay as they are.
   - Add missing `repo-base/.gitignore` entries to the generated `.gitignore` (`.env`, `/_dump/`).
3. **Apply the house conventions** from `apps/AGENTS.md`:
   - Biome and Vitest, plus a `check` script;
   - `start-*.bat` launchers, saved with CRLF;
   - `.env.example`.
4. Review dependencies and install scripts. Run the approved install and check once if the generator
   has not already done so. Report anything skipped.
