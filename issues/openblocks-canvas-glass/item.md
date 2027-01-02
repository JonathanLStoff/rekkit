---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:paint-canvasglass-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-canvas-canvas', '@openblocks-canvas-canvas-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: canvas glass: data files (content)

Write the data files for canvasglass under mods/openblocks/content/ (block with glass material and sound, not opaque, blockstate, block model as the canvas cube, item model for the hidden item form, loot table). No recipe: it is made by replacing a glass block. It is not in the creative tab: the tab is base's, so note it there, do not edit it.

Size: ~25k tokens.
Covers: canvasglass
Read first: spec canvasglass
Files: mods/openblocks/content/blocks/canvasglass.json, mods/openblocks/content/blockstates/canvasglass.json, mods/openblocks/content/models/block/canvasglass.json, mods/openblocks/content/models/item/canvasglass.json, mods/openblocks/content/loot_tables/canvasglass.json

## Comments

### 2026-12-30T12:07:09Z · @content-author

[content-author] done: Block, model, item and loot of the glass canvas; no creative entry, no recipe.
Files: mods/openblocks/content/data/openblocks/horizon/block/canvasglass.json, mods/openblocks/content/data/openblocks/loot_table/blocks/canvasglass.json, mods/openblocks/content/assets/openblocks/blockstates/canvasglass.json, mods/openblocks/content/assets/openblocks/models/block/canvasglass.json, mods/openblocks/content/assets/openblocks/items/canvasglass.json
TEST: make check-mods OK. Final build native-050b304-3c4455a1bca6. Placed as its own block passed (tt6). DEFERRED: none.

## Resolution

### 2026-12-30T12:07:10Z · @conductor

Block, model, item and loot of the glass canvas; no creative entry, no recipe.
