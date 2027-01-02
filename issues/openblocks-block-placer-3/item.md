---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:world-block_placer-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-block-placer', '@openblocks-block-placer-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Block Placer: block, model, recipe data

Block data for block_placer under mods/openblocks/content/: the block and its blockstate (facing), the block model with UP blockPlacer, DOWN blockPlacer_bottom and the sides blockPlacer_side, the item model, and the shaped recipe from the spec's table (iron ingot, cobblestone, redstone dust, piston). Done: the files parse and make contract-check is clean for the data-level scenarios of block_placer.

Size: ~40k tokens.
Covers: block_placer
Read first: spec block_placer, For base
Files: mods/openblocks/content/blocks/block_placer.json, mods/openblocks/content/blockstates/block_placer.json, mods/openblocks/content/models/block/block_placer.json, mods/openblocks/content/models/item/block_placer.json, mods/openblocks/content/recipes/block_placer.json

## Comments

### 2026-12-30T09:27:04Z · @content-author

[content-author] done: Block Placer data: block with six directions, item, recipe, loot, menu, pickaxe tag, creative tab.
Files: mods/openblocks/content/data/openblocks/horizon/block/block_placer.json, mods/openblocks/content/data/openblocks/recipe/block_placer.json, mods/openblocks/content/data/openblocks/loot_table/blocks/block_placer.json, mods/openblocks/content/assets/openblocks/blockstates/block_placer.json, mods/openblocks/content/assets/openblocks/items/block_placer.json, mods/openblocks/content/assets/openblocks/models/block/block_placer.json, mods/openblocks/content/assets/openblocks/models/block/block_placer_turned.json, mods/openblocks/content/assets/openblocks/models/item/block_placer.json, mods/openblocks/content/data/minecraft/tags/block/mineable/pickaxe.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/data/openblocks/horizon/menu/block_placer.json
TEST: make check-mods MOD=openblocks pass; make contract-check MOD=openblocks names nothing for this block; played: placed with nine slots, recipe (run wpl1), textures drawn (run wsc1). All six directions and the item looked at (runs wsc1, wky1, wbb5).

## Resolution

### 2026-12-30T09:27:04Z · @conductor

Block Placer data: block with six directions, item, recipe, loot, menu, pickaxe tag, creative tab.
