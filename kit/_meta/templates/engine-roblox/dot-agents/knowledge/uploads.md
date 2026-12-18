# Uploading to Roblox, and downloading from it

The rule that nothing is uploaded before the user asks is in `games/roblox/AGENTS.md`. This is how to do it once they
have.

## Before an upload

- **Prep every asset:** fix transparent edges on exported PNGs (never on sources), and normalize sounds. Roblox sounds
  are uploaded only as `.ogg`, never `.mp3` or `.wav`. Keep raw files untouched in `source/`.
- **Screen every picture first.** Look at each PNG at full size and leave out tobacco, alcohol, drugs, gore, religious
  or occult symbols and other regulated content, listing them for the user. Re-uploads are reviewed again, and a
  violation counts against the uploading account. Upload in small batches and stop at once on any moderation result or a
  Studio sign-out. Never click account dialogs (terms, appeals) for the user.

## Uploading and downloading

- **How:** `open_cloud_invoke` POST `/assets/v1/assets` with `creationContext.creator.groupId` set to the game's
  group, one file a call, then poll the operation and map results by operation id (moderation can turn a name into
  `####`). Pictures use `assetType` `Image` (`Decal` makes a stray decal too); animations need `contentType`
  `model/x-rbxm`. Never Studio's `upload_image`: it puts the file in the signed-in user's own inventory as
  `Assistant_*.png`. Record every id on the asset's card.
- **Downloading assets by id:** `assetdelivery.roblox.com` needs a login now. Use Open Cloud
  `GET https://apis.roblox.com/asset-delivery-api/v1/assetId/{id}` with an API key that has `legacy-asset:manage`
  (the user adds the scope), then fetch the CDN `location` it returns.
- **An animation from Studio:** `SerializationService:SerializeInstancesAsync({ keyframeSequence })`, base64 it,
  return it padded past 100k characters so the result is saved to a file, decode it with Python and upload it as
  above.
