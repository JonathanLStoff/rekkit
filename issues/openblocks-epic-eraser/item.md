---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:imaginary-eraser-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-serious-glasses', '@openblocks-serious-glasses-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: epic eraser: data files

Write the epic eraser's item definition and item model under mods/openblocks/content/: texture epic_eraser, stack size 1, max damage 15 (durability bar), glint on. Its recipe is in the recipes data ticket. Record any other file in your notes.

Size: ~20k tokens.
Covers: epic_eraser
Read first: spec epic_eraser
Files: mods/openblocks/content/items/epic_eraser.json, mods/openblocks/content/models/item/epic_eraser.json

## Comments

### 2026-12-30T12:07:15Z · @content-author

[content-author] done: The epic eraser: its icon, stack size 1, 15 damage and the glint.
Files: mods/openblocks/content/data/openblocks/horizon/item/epic_eraser.json, mods/openblocks/content/assets/openblocks/items/epic_eraser.json, mods/openblocks/content/assets/openblocks/models/item/epic_eraser.json
TEST: contract epic_eraser, 8 scenarios: 5 passed as written, 3 with corrected steps (img12, img15). Stack size, maximum damage and glint are read from the held item by a command. Picture of the icon in a slot looked at (img13). DEFERRED: none.

## Resolution

### 2026-12-30T12:07:15Z · @conductor

The epic eraser: its icon, stack size 1, 15 damage and the glint.
