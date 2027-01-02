---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:world-blockbreaker-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-block-breaker', '@openblocks-block-breaker-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Block Breaker: block, model, recipe data

Block data for blockbreaker under mods/openblocks/content/: the block and its blockstate (facing, the UP active variant), the block model with the faces UP blockBreaker, DOWN blockBreaker_bottom and the sides blockBreaker_side, the item model, and the shaped recipe from the spec's table (iron ingot, cobblestone, redstone dust, diamond_pickaxe). Textures are the keys of base's asset map. Done: the files parse and make contract-check is clean for the data-level scenarios of blockbreaker.

Size: ~40k tokens.
Covers: blockbreaker
Read first: spec blockbreaker, For base
Files: mods/openblocks/content/blocks/blockbreaker.json, mods/openblocks/content/blockstates/blockbreaker.json, mods/openblocks/content/models/block/blockbreaker.json, mods/openblocks/content/models/item/blockbreaker.json, mods/openblocks/content/recipes/blockbreaker.json

## Comments

### 2026-12-30T09:26:58Z · @content-author

[content-author] done: Block Breaker data: block, six directions with the active face, item, recipe, loot, pickaxe tag, creative tab.
Files: mods/openblocks/content/data/openblocks/horizon/block/blockbreaker.json, mods/openblocks/content/data/openblocks/recipe/blockbreaker.json, mods/openblocks/content/data/openblocks/loot_table/blocks/blockbreaker.json, mods/openblocks/content/assets/openblocks/blockstates/blockbreaker.json, mods/openblocks/content/assets/openblocks/items/blockbreaker.json, mods/openblocks/content/assets/openblocks/models/block/blockbreaker.json, mods/openblocks/content/assets/openblocks/models/block/blockbreaker_turned.json, mods/openblocks/content/assets/openblocks/models/block/blockbreaker_active.json, mods/openblocks/content/assets/openblocks/models/block/blockbreaker_active_turned.json, mods/openblocks/content/assets/openblocks/models/item/blockbreaker.json, mods/openblocks/content/data/minecraft/tags/block/mineable/pickaxe.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
TEST: make check-mods MOD=openblocks pass; make contract-check MOD=openblocks names nothing for this block; played: placed and tile entity, recipe (run wbb1). Pictures of all six directions, off and on, and of the item looked at beside the original's textures (runs wbb5, wsc1). The item looks to the right in a slot, as the original's (getInventoryRenderOrientation YN_XP). The turn of the mouth and back about their own axis is worked out from Orientation and is not compared with a running original. The recipe also takes a worn diamond pickaxe; the original's took only an unused one. Paths in the ticket (content/blocks, content/recipes) do not exist: the files are where the other blocks have them.

## Resolution

### 2026-12-30T09:26:58Z · @conductor

Block Breaker data: block, six directions with the active face, item, recipe, loot, pickaxe tag, creative tab.
