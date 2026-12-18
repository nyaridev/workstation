# Godot facts

Behaviour that surprised us, each with what to do instead.

- **Frames read back from the viewport** are linear when 2D renders in HDR: convert to RGBA8 and `linear_to_srgb()`
  before saving, or they look too dark.
- **`godot` is a `.cmd` shim:** a Rust tool's `Command::new("godot")` doesn't find it; look it up on PATH
  (`godot.exe`, `godot.cmd`, `godot`).
