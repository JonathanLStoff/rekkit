---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:paint-canvas-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-canvas-canvas', '@openblocks-canvas-canvas-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: canvas: data files (content)

Write the data files for canvas under mods/openblocks/content/ (block with sponge material, blockstate, block model as a cube with the face textures filled by the block entity at runtime, item model, loot table (the painted block's drop is handled by code, the table holds the default), shapeless-free shaped recipe ppp / pfp / ppp with paper and oak fence giving nine). Textures in the For base list, never in this ticket's files.

Size: ~30k tokens.
Covers: canvas
Read first: spec canvas
Files: mods/openblocks/content/blocks/canvas.json, mods/openblocks/content/blockstates/canvas.json, mods/openblocks/content/models/block/canvas.json, mods/openblocks/content/models/item/canvas.json, mods/openblocks/content/loot_tables/canvas.json, mods/openblocks/content/recipes/canvas.json

## Comments

### 2026-12-30T12:07:00Z · @content-author

[content-author] done: Block, model with a tint per side, item, loot, recipe, creative entry of the canvas.
Files: mods/openblocks/content/data/openblocks/horizon/block/canvas.json, mods/openblocks/content/data/openblocks/loot_table/blocks/canvas.json, mods/openblocks/content/data/openblocks/recipe/canvas.json, mods/openblocks/content/assets/openblocks/blockstates/canvas.json, mods/openblocks/content/assets/openblocks/models/block/canvas.json, mods/openblocks/content/assets/openblocks/items/canvas.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
TEST: make check-mods OK. Final build native-050b304-3c4455a1bca6. Crafting nine canvases passed (run tt6). Pictures looked at: in a slot, in the hand, on the ground, standing. DEFERRED: none.

## Resolution

### 2026-12-30T12:07:01Z · @conductor

Block, model with a tint per side, item, loot, recipe, creative entry of the canvas.
