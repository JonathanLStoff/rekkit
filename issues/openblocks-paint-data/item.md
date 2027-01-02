---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:paint-paintcan-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-paint-paint', '@openblocks-paint-paint-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: paint can: data files (content)

Write the data files for paintcan under mods/openblocks/content/ (block, blockstate, block model with the six faces and the lid pass on the up side only, item model, loot table that keeps the colour and amount components). No recipe: the paint mixer makes it. Textures are named in the For base list of the part outline, never in this ticket's files. Record any other file in your notes.

Size: ~30k tokens.
Covers: paintcan
Read first: spec paintcan
Files: mods/openblocks/content/blocks/paintcan.json, mods/openblocks/content/blockstates/paintcan.json, mods/openblocks/content/models/block/paintcan.json, mods/openblocks/content/models/item/paintcan.json, mods/openblocks/content/loot_tables/paintcan.json

## Comments

### 2026-12-30T12:08:05Z · @content-author

[content-author] done: Block, model with a tinted lid, item, loot and 16 creative entries of the paint can.
Files: mods/openblocks/content/data/openblocks/horizon/block/paintcan.json, mods/openblocks/content/data/openblocks/loot_table/blocks/paintcan.json, mods/openblocks/content/assets/openblocks/blockstates/paintcan.json, mods/openblocks/content/assets/openblocks/models/block/paintcan.json, mods/openblocks/content/assets/openblocks/items/paintcan.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
TEST: make check-mods OK. Final build native-050b304-3c4455a1bca6. Pictures: cans of four colours standing in four directions, on the ground, in slots with their bar, in the hand (tt16, tt2). DEFERRED: none.

## Resolution

### 2026-12-30T12:08:05Z · @conductor

Block, model with a tinted lid, item, loot and 16 creative entries of the paint can.
