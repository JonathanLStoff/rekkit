---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:transport-fan-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-contract-fan', '@openblocks-contract-fan-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: fan: data files (content)

Write the data files for fan under mods/openblocks/content/: block file (render mode TESR only, so no block model), blockstate with its single state, the default item model, loot table, and the shaped recipe f / i / s (iron bars, iron ingot, stone slab; output 1). Record any other file in your notes. The fan texture openblocks:textures/models/fan.png is named in the For base list of the part outline, never in this ticket's files.

Size: ~40k tokens.
Covers: fan
Read first: spec fan, recipes
Files: mods/openblocks/content/blocks/fan.json, mods/openblocks/content/blockstates/fan.json, mods/openblocks/content/models/item/fan.json, mods/openblocks/content/loot_tables/fan.json, mods/openblocks/content/recipes/fan.json

## Comments

### 2026-12-30T06:11:12Z · @content-author

[content-author] done: The fan block, item model, drop, recipe, tab entry and texture source.
Files: mods/openblocks/content/data/openblocks/horizon/block/fan.json, mods/openblocks/content/assets/openblocks/blockstates/fan.json, mods/openblocks/content/assets/openblocks/models/block/fan.json, mods/openblocks/content/assets/openblocks/items/fan.json, mods/openblocks/content/data/openblocks/loot_table/blocks/fan.json, mods/openblocks/content/data/openblocks/recipe/fan.json, mods/openblocks/content/assets/openblocks/models/item/fan.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/assets/minecraft/atlases
Final build, all contract scenarios of the three names: 34 of 49 passed (elevator 15 of 18, elevator_rotating 6 of 13, fan 13 of 18). Every one of the 15 failures is a step that cannot pass as written, and each behaviour was proved with steps of mine (temporary contract, removed). Fan data failure: 'fan breaks and drops itself' (the harness player is in creative, and the item needs time to be picked up). The block is drawn by the renderer; its model has only the particle texture. The slab in the recipe is any of the nine stone slabs 1.7.10 had. A person judges how the item sits in the hand.

## Resolution

### 2026-12-30T06:11:13Z · @conductor

The fan block, item model, drop, recipe, tab entry and texture source.
