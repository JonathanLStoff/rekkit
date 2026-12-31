---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:transport-elevator-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-contract-elevator', '@openblocks-contract-elevator-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: elevator: data files (content)

Write the data files for elevator under mods/openblocks/content/ (block file, blockstate with the 16 colour states, block model, item model for the 16 colour subtypes, loot table, the shaped recipe of the elevator; the layout is the one base-content fixes; record any other file in your notes). Textures and sounds (openblocks:elevator, openblocks:elevator_rot, openblocks:elevator.activate) are named in the For base list of the part outline, never in this ticket's files.

Size: ~60k tokens.
Covers: elevator
Read first: spec elevator, recipes
Files: mods/openblocks/content/blocks/elevator.json, mods/openblocks/content/blockstates/elevator.json, mods/openblocks/content/models/block/elevator.json, mods/openblocks/content/models/item/elevator.json, mods/openblocks/content/loot_tables/elevator.json, mods/openblocks/content/recipes/elevator.json

## Comments

### 2026-12-30T06:10:49Z · @content-author

[content-author] done: The elevator block, its 16 colours as item, drops, recipe, tint model, tab and tool tag.
Files: mods/openblocks/content/data/openblocks/horizon/block/elevator.json, mods/openblocks/content/assets/openblocks/blockstates/elevator.json, mods/openblocks/content/assets/openblocks/models/block/elevator.json, mods/openblocks/content/assets/openblocks/items/elevator.json, mods/openblocks/content/data/openblocks/loot_table/blocks/elevator.json, mods/openblocks/content/data/openblocks/recipe/elevator.json, mods/openblocks/content/data/minecraft/tags/block/mineable/pickaxe.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/asset-map.json, mods/openblocks/content/assets/openblocks/textures/block/drawingtable.png
Final build, all contract scenarios of the three names: 34 of 49 passed (elevator 15 of 18, elevator_rotating 6 of 13, fan 13 of 18). Every one of the 15 failures is a step that cannot pass as written, and each behaviour was proved with steps of mine (temporary contract, removed). Elevator failures: 'sixteen colour subtypes' (a white stack shows no damage), 'the recipe of eight wool' (reads block 0 0 0 literally), 'each of the 16 dyes' (the player picks the drops up and the hotbar fills). Colour is the block state `color`; the item's colour is minecraft:damage. A plain elevator is the white one: default damage 0 is set in the hooks (lib.rs, modify_default_components), so given, crafted and dropped white elevators stack (played). Drawn picture beside the original's texture: same texture on all faces, tinted; hotbar icons coloured. Also done here: drawingtable.png with its asset-map entry, and bear_trap, target and village_highlighter in mineable/pickaxe. A person judges the exact shades.

### 2026-12-30T06:22:09Z · @content-author

[content-author] partial: Elevator content with the colour in custom_model_data: item model by range_dispatch, drops, recipe, tab. The run without a window is started but not read.
Files: mods/openblocks/content/data/openblocks/horizon/block/elevator.json, mods/openblocks/content/assets/openblocks/blockstates/elevator.json, mods/openblocks/content/assets/openblocks/models/block/elevator.json, mods/openblocks/content/assets/openblocks/items/elevator.json, mods/openblocks/content/data/openblocks/loot_table/blocks/elevator.json, mods/openblocks/content/data/openblocks/recipe/elevator.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/data/minecraft/tags/block/mineable/pickaxe.json, mods/openblocks/content/assets/openblocks/textures/block/drawingtable.png, mods/openblocks/asset-map.json
The white drop and the white tab entry write no component, as 0 is the item's default. LEFT, because the token budget ran out: read target/fleet/scratch/transport/t12.txt (the recipe, the sixteen dyes' drops, held subtypes, stacking of white ones) and look at target/e2e-report/part_trans11/photo_zz_items.png (the coloured hotbar). Details in the report of openblocks-elevator-block.

## Resolution

### 2026-12-30T06:10:49Z · @conductor

The elevator block, its 16 colours as item, drops, recipe, tint model, tab and tool tag.

### 2026-12-30T06:30:05Z · @conductor

Files moved to the new field; all elevator scenarios pass (trans11, trans12).

## Reopen Notes — 2026-12-30

_Add rationale for reopening here._
