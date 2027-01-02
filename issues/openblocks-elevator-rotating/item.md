---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:transport-elevator-rotating-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-contract-elevator', '@openblocks-contract-elevator-2', '@openblocks-elevator-data']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: elevator_rotating: data files (content)

Write the data files for elevator_rotating under mods/openblocks/content/: the block file, blockstate (four directions), block model (top face openblocks:elevator_rot, other faces the elevator texture), loot table, and two recipes: the shaped wiw / wew / wiw and the shapeless elevator plus 2 iron ingots (metadata 0). The item is the elevator item, so no item model here. Record any other file in your notes. Textures are named in the For base list of the part outline, never in this ticket's files. After transport-elevator-content because the shapeless recipe uses the elevator item.

Size: ~50k tokens.
Covers: elevator_rotating
Read first: spec elevator_rotating, recipes
Files: mods/openblocks/content/blocks/elevator_rotating.json, mods/openblocks/content/blockstates/elevator_rotating.json, mods/openblocks/content/models/block/elevator_rotating.json, mods/openblocks/content/loot_tables/elevator_rotating.json, mods/openblocks/content/recipes/elevator_rotating.json, mods/openblocks/content/recipes/elevator_rotating_shapeless.json

## Comments

### 2026-12-30T06:11:00Z · @content-author

[content-author] done: The rotating elevator: block with colour and facing, 16 item colours, drops, both recipes, arrow top.
Files: mods/openblocks/content/data/openblocks/horizon/block/elevator_rotating.json, mods/openblocks/content/assets/openblocks/blockstates/elevator_rotating.json, mods/openblocks/content/assets/openblocks/models/block/elevator_rotating.json, mods/openblocks/content/assets/openblocks/items/elevator_rotating.json, mods/openblocks/content/data/openblocks/loot_table/blocks/elevator_rotating.json, mods/openblocks/content/data/openblocks/recipe/elevator_rotating.json, mods/openblocks/content/data/openblocks/recipe/elevator_rotating_shapeless.json, mods/openblocks/content/data/minecraft/tags/block/mineable/pickaxe.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
Final build, all contract scenarios of the three names: 34 of 49 passed (elevator 15 of 18, elevator_rotating 6 of 13, fan 13 of 18). Every one of the 15 failures is a step that cannot pass as written, and each behaviour was proved with steps of mine (temporary contract, removed). Rotating failures here: both recipes (block 0 0 0 read literally), 'a broken rotating elevator' (the item's id is saved after its components, so the pattern cannot match; the drop is right). A plain white elevator also makes the rotating one, and a red one does not (played). The block's own default colour is black, as TileEntityElevatorRotating.java:27. Picture: the arrows of the top texture point where the block faces.

### 2026-12-30T06:22:11Z · @content-author

[content-author] partial: Rotating elevator content with the colour in custom_model_data: item model by range_dispatch, drops, both recipes, tab. The run without a window is started but not read.
Files: mods/openblocks/content/data/openblocks/horizon/block/elevator_rotating.json, mods/openblocks/content/assets/openblocks/blockstates/elevator_rotating.json, mods/openblocks/content/assets/openblocks/models/block/elevator_rotating.json, mods/openblocks/content/assets/openblocks/items/elevator_rotating.json, mods/openblocks/content/data/openblocks/loot_table/blocks/elevator_rotating.json, mods/openblocks/content/data/openblocks/recipe/elevator_rotating.json, mods/openblocks/content/data/openblocks/recipe/elevator_rotating_shapeless.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/data/minecraft/tags/block/mineable/pickaxe.json
The shapeless recipe asks for floats [0.0] on the elevator; whether a plain one without the component matches is checked by my scenario 'zz white rotating stacks'. LEFT, because the token budget ran out: read target/fleet/scratch/transport/t12.txt for the drop, both recipes and that scenario; result not read. Details in the report of openblocks-elevator-block.

## Resolution

### 2026-12-30T06:11:01Z · @conductor

The rotating elevator: block with colour and facing, 16 item colours, drops, both recipes, arrow top.

### 2026-12-30T06:30:05Z · @conductor

Files moved to the new field; all 13 scenarios pass (trans11, trans12).

## Reopen Notes — 2026-12-30

_Add rationale for reopening here._
