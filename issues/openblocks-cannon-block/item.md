---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:world-cannon-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-cannon-contract', '@openblocks-cannon-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Cannon: block and recipe data

Block data for cannon under mods/openblocks/content/: the block (rock material, not opaque, no collision, the TESR-only render, placed on top of a solid block) and its blockstate with no block model, the item model, and the shaped recipe from the spec's table (dispenser, iron bars, iron ingot, block of redstone). Done: the files parse and make contract-check is clean for the data-level scenarios of cannon.

Size: ~40k tokens.
Covers: cannon
Read first: spec cannon, For base
Files: mods/openblocks/content/blocks/cannon.json, mods/openblocks/content/blockstates/cannon.json, mods/openblocks/content/models/item/cannon.json, mods/openblocks/content/recipes/cannon.json

## Comments

### 2026-12-30T02:57:03Z · @conductor

The pointer is ready: implement ox::base::pointer::Pointable<Game<'_>> (on_pointing_start(game, at), on_pointing_end(game, at, hit)), call crate::base::pointer::takes_pointer("openblocks:cannon", Cannon) in the cannon's register, and remove the allow(dead_code) on takes_pointer. Then play the pointer contract's 3 cannon scenarios (levels 2 and 3), not played yet.

### 2026-12-30T10:22:12Z · @content-author

[content-author] done: Cannon: block, item model, blockstate, loot, recipe, atlas, creative tab.
Files: mods/openblocks/content/data/openblocks/horizon/block/cannon.json, mods/openblocks/content/data/openblocks/loot_table/blocks/cannon.json, mods/openblocks/content/data/openblocks/recipe/cannon.json, mods/openblocks/content/assets/openblocks/blockstates/cannon.json, mods/openblocks/content/assets/openblocks/items/cannon.json, mods/openblocks/content/assets/openblocks/models/block/cannon.json, mods/openblocks/content/assets/openblocks/models/item/cannon.json, mods/openblocks/content/assets/minecraft/atlases/blocks.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
PLAYED: placed on top, refused on a side, no collision, recipe, drops when the block under it goes: all pass as written (runs wc1, wc2). PICTURES: the item in the slot and in the hand (wc2): the whole model at rest, barrel up 45 degrees.
The item model is the original's four parts as elements (the fan's way), the texture mirrored as ModelRenderer.mirror does. Hardness 1 and stone sound are OpenBlock's defaults; it needs a pickaxe (rock).

## Resolution

### 2026-12-30T10:22:12Z · @conductor

Cannon: block, item model, blockstate, loot, recipe, atlas, creative tab.
