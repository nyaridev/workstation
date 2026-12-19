# Asset set, pack or brand kit

- **An asset for one game only doesn't go here.** It goes in that game home's `assets/<type>/<use>/<asset>/`
  (`games/AGENTS.md`).
- **Library set** (reusable) → `assets/library/<category>/<set>/`:
  1. `new-from-template.ps1 -Template asset-set -Destination assets/library/<category>/<set> -Name <set> -Title "<Title>"`
  2. Fill in the card (`assets/AGENTS.md`): origin, license, how to make it again, where it's used.

  Library sets don't get a `.workstation`.
- **Pack** (the assets are the product: UGC items, a model pack) → `assets/packs/<name>/`:
  1. Use the `asset-set` template for the pack's card.
  2. Add type folders (`models/`, `textures/`, `marketing/`) as items arrive, one folder per item with `source/` and
     `export/`.

  Keep heavy sources out of Git. Use kind `asset-pack` in shared registration.
- **Brand kit** → `assets/brands/<brand>/`: logo sources and exports, colors, fonts, and usage notes in a `README.md`.
