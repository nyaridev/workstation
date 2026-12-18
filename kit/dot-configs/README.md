# .configs/

- This folder holds the tool configs every project on a machine shares, so a new machine gets the same setup.
- Each tool's own config file in your home folder only points here.

Example: `~/.cargo/config.toml` holds one `include` line, so every `cargo build` on this machine puts its intermediate
files in `_cache/cargo-build/` instead of the project's `target/`.

| Path | What | Connected by |
|---|---|---|
| `.cargo/config.toml` | Cargo: where intermediate build files go | the `include` line in `~/.cargo/config.toml` (Cargo 1.94 or newer) |

## Rules

- **Connect a machine** with the commands in the workstation's `README.md` → Set up a machine. They differ between
  Windows and macOS or Linux, so give the user the ones for their system.
- **Paths in here are relative,** so the files work wherever the workstation sits. Cargo reads them from `.configs/`.
- **To add a config:** put it here under the tool's own folder name, add a row, and add its connect command for both
  Windows and macOS or Linux to the same README section.
- **A project's own config still wins,** so don't repeat these settings in a repo.
