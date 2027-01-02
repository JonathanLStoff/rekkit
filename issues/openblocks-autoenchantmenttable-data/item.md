---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-autoenchantmenttable-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-autoenchantmenttable-contract', '@openblocks-autoenchantmenttable-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: autoenchantmenttable: data files

Write the data files for autoenchantmenttable under mods/openblocks/content/ (block file, blockstate, block and item models, loot table, its one recipe from Config per the outline). The model follows the shape of the block (for the vacuumhopper and autoanvil the body is drawn by the renderer: the block model is the item model only). Done: the files exist and match the contract; make contract-check clean for autoenchantmenttable.

Size: ~30k tokens.
Covers: autoenchantmenttable
Read first: spec autoenchantmenttable
Java: Config
Files: mods/openblocks/content/blocks/autoenchantmenttable.json, mods/openblocks/content/blockstates/autoenchantmenttable.json, mods/openblocks/content/models/block/autoenchantmenttable.json, mods/openblocks/content/models/item/autoenchantmenttable.json, mods/openblocks/content/loot_tables/autoenchantmenttable.json, mods/openblocks/content/recipes/autoenchantmenttable.json

## Comments

### 2026-12-30T23:52:25Z · @content-author

[content-author] done: Block, menu, recipe, loot, models, creative tab entry of the auto enchantment table; 12 px high, placed, crafted, broken in game.
Files: mods/openblocks/content/data/openblocks/horizon/block/autoenchantmenttable.json, mods/openblocks/content/data/openblocks/horizon/menu/autoenchantmenttable.json, mods/openblocks/content/data/openblocks/recipe/autoenchantmenttable.json, mods/openblocks/content/data/openblocks/loot_table/blocks/autoenchantmenttable.json, mods/openblocks/content/assets/openblocks/blockstates/autoenchantmenttable.json, mods/openblocks/content/assets/openblocks/items/autoenchantmenttable.json, mods/openblocks/content/assets/openblocks/models/block/autoenchantmenttable.json, mods/openblocks/content/assets/minecraft/atlases/blocks.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, planning/mods/openblocks.contract/zz_autoenchant.json
Runs: aeu1, aeu2, aed1 on build 1 (native-050b304-e521a70ecb5d); aed2, aed3, aed4, aed5, aeu3 on build 2 (native-050b304-cbbfb998f36e). My last sources are those of build 2. Passed on build 2: placed 0.75 tall, broken in survival, crafted (aeu3), world from two sides and item in slot (aed2, pictures looked at). check-mods OK.

## Resolution

### 2026-12-30T23:52:26Z · @conductor

Block, menu, recipe, loot, models, creative tab entry of the auto enchantment table; 12 px high, placed, crafted, broken in game.
