# Roblox engine facts

Behaviour that surprised us, each with what to do instead.

- `BillboardGui.StudsOffsetWorldSpace` follows the adornee's own axes. An upright cylinder is turned 90° about Z, so
  use `part.CFrame:VectorToObjectSpace(Vector3.new(0, height, 0))`.
- CSG cutters overflow every face they remove by about 0.01; a cutter flush with a face leaves it showing. Pieces
  unioned together overlap a little.
- `GetPartBoundsInBox` tests bounding boxes (cylinders' corners give false hits): use `GetPartsInPart` with a probe.
- Text: `UITextSizeConstraint.MaxTextSize` is in screen pixels (a UIScale doesn't scale it); `TextScaled` ignores rich
  text size tags; `AutomaticSize` Y on a wrapped TextScaled label sizes from screen pixels, so set its height from
  `TextService:GetTextBoundsAsync`; `TextSize` tops out at 100.
- A `ScreenGui` from `Instance.new` uses `ZIndexBehavior` Global, one made in Studio uses Sibling.
- Studio caches an `rbxasset://` file (and a failed load) per path for the session: copy under a new name to reload.
  A Studio update makes a new version folder without the files you copied into `content/`.
- Cloud fonts load by id (`Font.fromId`); `Font.fromName` silently falls back to Source Sans. Check a font with
  `TextService:GetFamilyInfoAsync("rbxassetid://<id>")`.
