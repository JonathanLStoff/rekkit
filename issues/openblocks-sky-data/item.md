---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:decor-sky-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-sky-contract', '@openblocks-sky-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: sky: data files (content)

Write the data files for sky under mods/openblocks/content/sky/: the block file (material iron), the blockstate with the four states (powered and inverted), the inactive model (an ordinary cube with texture sky_inactive), the item model with its two items (normal and inverted; the inverted item's tooltip is its own lang key), the loot table (the block drops itself) and the recipes: normal x6 from shape geg / gsg / geg (c:glass/colorless, minecraft:ender_eye, minecraft:end_stone), and the two shapeless flips with minecraft:redstone_torch, normal to inverted and inverted to normal. Record any other file in your notes. Done: the files are valid and the three recipes are the ones named.

Size: ~50k tokens.
Covers: sky
Read first: spec sky, For base
Java: BlockSky, ItemSkyBlock
Files: mods/openblocks/content/sky/block.json, mods/openblocks/content/sky/blockstate.json, mods/openblocks/content/sky/model.json, mods/openblocks/content/sky/item_model.json, mods/openblocks/content/sky/loot_table.json, mods/openblocks/content/sky/recipe.json

## Comments

### 2026-12-30T09:16:37Z · @content-author

[content-author] done: Sky block's data: states, models, item, three recipes, loot with the inverted mark, tag, both variants in the creative tab.
Files: mods/openblocks/content/assets/openblocks/blockstates/sky.json, mods/openblocks/content/assets/openblocks/models/block/sky.json, mods/openblocks/content/assets/openblocks/models/block/sky_active.json, mods/openblocks/content/assets/openblocks/items/sky.json, mods/openblocks/content/data/openblocks/horizon/block/sky.json, mods/openblocks/content/data/openblocks/loot_table/blocks/sky.json, mods/openblocks/content/data/openblocks/recipe/sky.json, mods/openblocks/content/data/openblocks/recipe/sky_inverted.json, mods/openblocks/content/data/openblocks/recipe/sky_normal.json
TEST: cargo test (232 passed), cargo clippy, hooks test (19 passed) and clippy, check-mods: all pass at the end. IN GAME: the three recipe scenarios passed in run decor3; a broken inverted sky drops the inverted item (own proof, run decg1), a normal one the normal item (decor5, decs7). DEFERRED: the map colour (the original's is fog's). CORE-NEEDS: none.

## Resolution

### 2026-12-30T09:16:37Z · @conductor

Sky block's data: states, models, item, three recipes, loot with the inverted mark, tag, both variants in the creative tab.
