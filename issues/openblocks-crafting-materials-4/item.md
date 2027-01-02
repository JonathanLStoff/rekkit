---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:base-materials-content-4
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-contracts-sketching', '@openblocks-contracts-b-4']
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Crafting materials data (4): sketching_pencil, pointer

For each name, its three data files. sketching_pencil: a plain item, max stack 64, recipe with the coal tag minecraft:coals and c:rods/wooden. pointer: generic_unstackable item with max stack 1, creative tab tabOpenBlocks, sprite pointer, recipe with minecraft:white_wool (metadata 0 only). Item models take their sprites from the asset map. The `**/<name>.json` entries stand for those three files of one name. The pointer's behaviour is base-pointer's, not this ticket's. Done: each file is valid JSON, the recipes match the contract scenarios, make check-mods MOD=openblocks is clean.

Size: ~80k tokens.
Covers: sketching_pencil, pointer
Read first: spec The eleven materials (one id each), pointer (behaviour), Tags and vanilla names
Java: MetasGeneric:14-169, MetaPointer:17-62
Files: mods/openblocks/content/**/sketching_pencil.json, mods/openblocks/content/**/pointer.json

## Comments

### 2026-12-30T02:42:58Z · @content-author

[content-author] done: sketching_pencil, pointer: item file, item model and recipe written; their recipe scenarios pass in the game
Files: mods/openblocks/content/data/openblocks/horizon/item/sketching_pencil.json, mods/openblocks/content/data/openblocks/recipe/sketching_pencil.json, mods/openblocks/content/assets/openblocks/items/sketching_pencil.json, mods/openblocks/content/assets/openblocks/models/item/sketching_pencil.json, mods/openblocks/content/data/openblocks/horizon/item/pointer.json, mods/openblocks/content/data/openblocks/recipe/pointer.json, mods/openblocks/content/assets/openblocks/items/pointer.json, mods/openblocks/content/assets/openblocks/models/item/pointer.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
Shapes for later agents: item file = template minecraft:iron_ingot + max_stack_size + rarity (no behaviour comes with that template); recipe = one minecraft:crafting_shaped file named after the item, tags as "#c:..."; models, items/ and the creative tab come from `make content-gen`. Where the original lists a second, mirrored shape there is one recipe file: the game matches a shaped recipe's mirror image itself, and the 'shape two' scenarios of beam and crane_magnet pass that way. The creative tab file (horizon/creative_tab/openblocks.json) is written by content-gen, which the brief says to run, not by hand. TEST: make check-mods MOD=openblocks clean; contract-check OWNER=content-author names none of the eleven materials (it still fails for blocks of later groups). PLAYED: try.py run materials1 on a build with all eleven items, 51 scenarios, 6 failed: 3 need items of later groups (guide, pedometer, tank), 1 a recipe of the glider group, 2 are contract mistakes in pointer.json and sketching_pencil.json (reported under -4). Every recipe scenario of the eleven materials passes. Difference from the original: the game trims the empty third column of the pointer's pattern ("w  /ww /w  "), so the shape also crafts one column to the right.

### 2026-12-30T02:56:46Z · @content-author

[content-author] done: sketching_pencil, pointer: item file, item model and recipe written; all their level 1 and 4 scenarios pass in the game
Files: mods/openblocks/content/data/openblocks/horizon/item/sketching_pencil.json, mods/openblocks/content/data/openblocks/recipe/sketching_pencil.json, mods/openblocks/content/assets/openblocks/items/sketching_pencil.json, mods/openblocks/content/assets/openblocks/models/item/sketching_pencil.json, mods/openblocks/content/data/openblocks/horizon/item/pointer.json, mods/openblocks/content/data/openblocks/recipe/pointer.json, mods/openblocks/content/assets/openblocks/items/pointer.json, mods/openblocks/content/assets/openblocks/models/item/pointer.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
Shapes for later agents: item file = template minecraft:iron_ingot + max_stack_size + rarity (no behaviour comes with that template); recipe = one minecraft:crafting_shaped file named after the item, tags as "#c:..."; models, items/ and the creative tab come from `make content-gen`. Where the original lists a second, mirrored shape there is one recipe file: the game matches a shaped recipe's mirror image itself, and the 'shape two' scenarios of beam and crane_magnet pass that way. The creative tab file (horizon/creative_tab/openblocks.json) is written by content-gen, which the brief says to run, not by hand. TEST: make check-mods MOD=openblocks was clean with all eleven materials in; it fails now on assets/openblocks/sounds/BWV565.ogg (capitals in a resource path), a file another agent added since; contract-check OWNER=content-author names none of the eleven materials (it still fails for blocks of later groups). PLAYED (try.py runs materials2 and materials4): of the eleven contracts' 50 scenarios 47 pass; the 3 not played are the pointer's use on a cannon (levels 2 and 3), which need the cannon. The other failures of those runs are scenarios of later groups' items that only share a word with the regex. Difference from the original: the game trims the empty third column of the pointer's pattern ("w  /ww /w  "), so the shape also crafts one column to the right.

### 2026-12-30T02:56:47Z · @conductor

Report filed, status not changed to done: issuectl close openblocks-crafting-materials-4: Error: validation: issue openblocks-crafting-materials-4 already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-30T02:42:58Z · @conductor

sketching_pencil, pointer: item file, item model and recipe written; their recipe scenarios pass in the game
