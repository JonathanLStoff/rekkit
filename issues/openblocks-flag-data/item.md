---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:decor-flag-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-flag-donation', '@openblocks-flag-donation-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: flag: data files (content)

Write the data files for flag under mods/openblocks/content/flag/: the block file (material circuits, not opaque, no collision, render through its tile entity only, so no block model), the blockstate with its 16 colour states, the item model with the 16 colour items, the loot table (the flag drops itself) and the recipe: 3 flags from carpet (any colour, minecraft:carpets) and c:rods/wooden in the shape scc / sc / s. The block's icon is the vanilla planks_oak texture. Record any other file in your notes. Done: the files are valid and the recipe is the one named.

Size: ~40k tokens.
Covers: flag
Read first: spec flag, For base
Java: BlockFlag#func_149651_a, ItemFlagBlock
Files: mods/openblocks/content/flag/block.json, mods/openblocks/content/flag/blockstate.json, mods/openblocks/content/flag/item_model.json, mods/openblocks/content/flag/loot_table.json, mods/openblocks/content/flag/recipe.json

## Comments

### 2026-12-30T09:16:31Z · @content-author

[content-author] done: Flag's data: six facings without collision, item model in 16 tints, recipe, loot, 16 flags in the creative tab.
Files: mods/openblocks/content/assets/openblocks/blockstates/flag.json, mods/openblocks/content/assets/openblocks/models/block/flag.json, mods/openblocks/content/assets/openblocks/models/item/flag.json, mods/openblocks/content/assets/openblocks/items/flag.json, mods/openblocks/content/data/openblocks/horizon/block/flag.json, mods/openblocks/content/data/openblocks/loot_table/blocks/flag.json, mods/openblocks/content/data/openblocks/recipe/flag.json, mods/openblocks/content/assets/minecraft/atlases/blocks.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
TEST: cargo test (232 passed), cargo clippy, hooks test (19 passed) and clippy, check-mods: all pass at the end. IN GAME: recipe, six facings and the neighbour scenarios passed in run decg2; all 16 items seen in a chest in decs3. A broken flag drops colour 0 as in the original (BlockFlag has no damageDropped). contract-check still says 'the model draws nothing' and 'the blockstate does not turn the model' for flag, as for fan and tank: the block is drawn by code. DEFERRED: none.

## Resolution

### 2026-12-30T09:16:31Z · @conductor

Flag's data: six facings without collision, item model in 16 tints, recipe, loot, 16 flags in the creative tab.
