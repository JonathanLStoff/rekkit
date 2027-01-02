---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:paint-paintmixer-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-paint-paint', '@openblocks-paint-paint-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: paint mixer: data files (content)

Write the data files for paintmixer under mods/openblocks/content/ (block with the TESR-only render mode, blockstate, block model (the block itself is drawn by the block entity renderer, so the model is the placement shape), item model, loot table, shaped recipe ooo / i i / iii with obsidian and c:ingots/iron). Textures and models/paintmixer.png are named in the For base list, never in this ticket's files.

Size: ~30k tokens.
Covers: paintmixer
Read first: spec paintmixer
Files: mods/openblocks/content/blocks/paintmixer.json, mods/openblocks/content/blockstates/paintmixer.json, mods/openblocks/content/models/block/paintmixer.json, mods/openblocks/content/models/item/paintmixer.json, mods/openblocks/content/loot_tables/paintmixer.json, mods/openblocks/content/recipes/paintmixer.json

## Comments

### 2026-12-30T15:05:22Z · @content-author

[content-author] done: The paint mixer has its block, item model with the seven boxes, recipe, loot table that keeps colour and ink, menu file, tag and atlas entry.
Files: mods/openblocks/content/data/openblocks/horizon/block/paintmixer.json, mods/openblocks/content/data/openblocks/horizon/menu/paintmixer.json, mods/openblocks/content/assets/openblocks/blockstates/paintmixer.json, mods/openblocks/content/assets/openblocks/models/block/paintmixer.json, mods/openblocks/content/assets/openblocks/models/item/paintmixer.json, mods/openblocks/content/assets/openblocks/items/paintmixer.json, mods/openblocks/content/data/openblocks/loot_table/blocks/paintmixer.json, mods/openblocks/content/data/openblocks/recipe/paintmixer.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/data/minecraft/tags/block/mineable/pickaxe.json, mods/openblocks/content/assets/minecraft/atlases/blocks.json
Played: pmF without a window: four directions and placed by a player, crafted, passed as written; the drop with colour 255 and cyan 1.5 passed with corrected steps. Looked at: the back and sides (pmD), the front with the can (pmE). NOT looked at closely: the item in the hand and in a slot (only its edge is in a picture). make contract-check says of the block model that it draws nothing and does not turn (7 lines): the mixer is drawn by code, like the donation station and the cannon, which have the same lines. Shared files were changed with the Edit tool only, own lines only. cargo test (485 passed), cargo clippy on the rules (no warning), make check-mods: pass. make hooks-cargo CMD=clippy: no error; its 4 other warnings are in files of other agents.

## Resolution

### 2026-12-30T15:05:23Z · @conductor

The paint mixer has its block, item model with the seven boxes, recipe, loot table that keeps colour and ink, menu file, tag and atlas entry.
