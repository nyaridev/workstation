# Studio through the MCP

What the Roblox Studio MCP tools do differently from what you'd expect.

- **`execute_luau` runs in its own Lua VM.** In a play test, `require` of a game module gives a fresh, unstarted copy.
  Test through what the game changes: attributes, instances, `get_console_output` and `LogService`. Press guis with
  `user_mouse_input` by `instance_path`; a click by screen coordinates can pass through to the game. Move characters
  with keys held through `user_keyboard_input`: `Humanoid:Move` from a script doesn't start the game's own movement. To
  call the game's own code, add a temporary hook that listens to a `workspace` attribute, then remove it.
- **Every `execute_luau` call is its own ChangeHistory recording.** `TryBeginRecording` returns nil there, and
  `FinishRecording` breaks the tool until Studio restarts. Never script `Undo`/`Redo` against the user's place: it undoes
  their work. Revert by moving or dumping, and prove undo on a scratch folder.
- **`require` caches modules:** require a `:Clone()` of the synced module to see fresh source. Before starting play
  after an edit, check the synced `Source` holds the edit.
- **Captures:** `screen_capture` draws SurfaceGuis, but one given `camera_position` draws their faces without text or
  effects, so aim the Studio camera instead. It never draws BillboardGuis (rebuild one into a temporary ScreenGui to
  look at it), and edit-mode previews in StarterGui need `StarterGui.ShowDevelopmentGui` on. It times out while Studio
  isn't drawing (minimized, or the screen off): don't retry, check layout from `execute_luau` (`AbsoluteSize`,
  `TextBounds`). After a timeout the next capture can return the late image, so check it shows what you asked for.
- **Shared Studio:** drive a play test only after your own `start_stop_play` succeeded; on any error treat Play as
  another session's. Check `workspace.CurrentCamera.ViewportSize` isn't 1 × 1 first: then no key input arrives.
- **No localhost:** `HttpService` to `127.0.0.1` is refused by the Assistant's allowlist (a security setting: leave
  it). Paste content in `[==[ ]==]`, or load a `.rbxmx` from Studio's content folder with
  `game:GetObjects("rbxasset://...")`.
- **Output limits:** results are cut at 100k characters. `_G` survives between calls in one session, but not reliably
  across a sync.
