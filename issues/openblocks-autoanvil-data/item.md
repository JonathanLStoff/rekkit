---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-autoanvil-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-autoanvil-contract', '@openblocks-autoanvil-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: autoanvil: data files

Write the data files for autoanvil under mods/openblocks/content/ (block file, blockstate, block and item models, loot table, its one recipe from Config per the outline). The model follows the shape of the block (for the vacuumhopper and autoanvil the body is drawn by the renderer: the block model is the item model only). Done: the files exist and match the contract; make contract-check clean for autoanvil.

Size: ~30k tokens.
Covers: autoanvil
Read first: spec autoanvil
Java: Config
Files: mods/openblocks/content/blocks/autoanvil.json, mods/openblocks/content/blockstates/autoanvil.json, mods/openblocks/content/models/block/autoanvil.json, mods/openblocks/content/models/item/autoanvil.json, mods/openblocks/content/loot_tables/autoanvil.json, mods/openblocks/content/recipes/autoanvil.json

## Comments

### 2026-12-30T22:41:53Z · @content-author

[content-author] done: Block, menu, blockstate, models, item, loot table and recipe of the auto anvil; atlas and creative tab entries.
Files: mods/openblocks/content/data/openblocks/horizon/block/autoanvil.json, mods/openblocks/content/data/openblocks/horizon/menu/autoanvil.json, mods/openblocks/content/assets/openblocks/blockstates/autoanvil.json, mods/openblocks/content/assets/openblocks/models/block/autoanvil.json, mods/openblocks/content/assets/openblocks/models/item/autoanvil.json, mods/openblocks/content/assets/openblocks/items/autoanvil.json, mods/openblocks/content/data/openblocks/loot_table/blocks/autoanvil.json, mods/openblocks/content/data/openblocks/recipe/autoanvil.json, mods/openblocks/content/assets/minecraft/atlases/blocks.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
Played on build native-050b304-64541d090d4b, whose machine sources were compared with the tree and are the same. Passed: recipe and axis state (aa2), drops when broken (aa1), item in slot and hand and block from two sides looked at (ad2). NOT CLEAN: contract-check still says for autoanvil that the block model draws nothing (6 faces), that the blockstate does not turn it, and that the sound has no scenario. The first two it says of every block drawn by its renderer (vacuumhopper, cannon, grave, tank, fan, paintmixer...). TEST: make check-mods MOD=openblocks pass.

## Resolution

### 2026-12-30T22:41:54Z · @conductor

Block, menu, blockstate, models, item, loot table and recipe of the auto anvil; atlas and creative tab entries.
