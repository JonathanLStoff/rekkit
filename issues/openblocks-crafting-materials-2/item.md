---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:base-materials-content-2
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-contracts-crane', '@openblocks-contracts-b-2']
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Crafting materials data (2): crane_magnet, line, map_controller

For each name, its three data files: the item file (plain item, max stack 64, creative tab tabOpenBlocks, sprite named after the meta), its item model (the sprite comes from the asset map, not a texture file here), and its recipe (crane_magnet has two mirrored shapes; line's string is minecraft:string and its slime balls the c:slime_balls tag). The `**/<name>.json` entries stand for those three files of one name. A plain item has no behaviour, so no code ticket. Done: each file is valid JSON, the recipes match the contract scenarios, make check-mods MOD=openblocks is clean.

Size: ~80k tokens.
Covers: crane_magnet, line, map_controller
Read first: spec The eleven materials (one id each), Tags and vanilla names
Java: MetasGeneric:14-169
Files: mods/openblocks/content/**/crane_magnet.json, mods/openblocks/content/**/line.json, mods/openblocks/content/**/map_controller.json

## Comments

### 2026-12-30T02:42:53Z · @content-author

[content-author] done: crane_magnet, line, map_controller: item file, item model and recipe written; their recipe scenarios pass in the game
Files: mods/openblocks/content/data/openblocks/horizon/item/crane_magnet.json, mods/openblocks/content/data/openblocks/recipe/crane_magnet.json, mods/openblocks/content/assets/openblocks/items/crane_magnet.json, mods/openblocks/content/assets/openblocks/models/item/crane_magnet.json, mods/openblocks/content/data/openblocks/horizon/item/line.json, mods/openblocks/content/data/openblocks/recipe/line.json, mods/openblocks/content/assets/openblocks/items/line.json, mods/openblocks/content/assets/openblocks/models/item/line.json, mods/openblocks/content/data/openblocks/horizon/item/map_controller.json, mods/openblocks/content/data/openblocks/recipe/map_controller.json, mods/openblocks/content/assets/openblocks/items/map_controller.json, mods/openblocks/content/assets/openblocks/models/item/map_controller.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
Shapes for later agents: item file = template minecraft:iron_ingot + max_stack_size + rarity (no behaviour comes with that template); recipe = one minecraft:crafting_shaped file named after the item, tags as "#c:..."; models, items/ and the creative tab come from `make content-gen`. Where the original lists a second, mirrored shape there is one recipe file: the game matches a shaped recipe's mirror image itself, and the 'shape two' scenarios of beam and crane_magnet pass that way. The creative tab file (horizon/creative_tab/openblocks.json) is written by content-gen, which the brief says to run, not by hand. TEST: make check-mods MOD=openblocks clean; contract-check OWNER=content-author names none of the eleven materials (it still fails for blocks of later groups). PLAYED: try.py run materials1 on a build with all eleven items, 51 scenarios, 6 failed: 3 need items of later groups (guide, pedometer, tank), 1 a recipe of the glider group, 2 are contract mistakes in pointer.json and sketching_pencil.json (reported under -4). Every recipe scenario of the eleven materials passes.

### 2026-12-30T02:56:41Z · @content-author

[content-author] done: crane_magnet, line, map_controller: item file, item model and recipe written; all their level 1 and 4 scenarios pass in the game
Files: mods/openblocks/content/data/openblocks/horizon/item/crane_magnet.json, mods/openblocks/content/data/openblocks/recipe/crane_magnet.json, mods/openblocks/content/assets/openblocks/items/crane_magnet.json, mods/openblocks/content/assets/openblocks/models/item/crane_magnet.json, mods/openblocks/content/data/openblocks/horizon/item/line.json, mods/openblocks/content/data/openblocks/recipe/line.json, mods/openblocks/content/assets/openblocks/items/line.json, mods/openblocks/content/assets/openblocks/models/item/line.json, mods/openblocks/content/data/openblocks/horizon/item/map_controller.json, mods/openblocks/content/data/openblocks/recipe/map_controller.json, mods/openblocks/content/assets/openblocks/items/map_controller.json, mods/openblocks/content/assets/openblocks/models/item/map_controller.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
Shapes for later agents: item file = template minecraft:iron_ingot + max_stack_size + rarity (no behaviour comes with that template); recipe = one minecraft:crafting_shaped file named after the item, tags as "#c:..."; models, items/ and the creative tab come from `make content-gen`. Where the original lists a second, mirrored shape there is one recipe file: the game matches a shaped recipe's mirror image itself, and the 'shape two' scenarios of beam and crane_magnet pass that way. The creative tab file (horizon/creative_tab/openblocks.json) is written by content-gen, which the brief says to run, not by hand. TEST: make check-mods MOD=openblocks was clean with all eleven materials in; it fails now on assets/openblocks/sounds/BWV565.ogg (capitals in a resource path), a file another agent added since; contract-check OWNER=content-author names none of the eleven materials (it still fails for blocks of later groups). PLAYED (try.py runs materials2 and materials4): of the eleven contracts' 50 scenarios 47 pass; the 3 not played are the pointer's use on a cannon (levels 2 and 3), which need the cannon. The other failures of those runs are scenarios of later groups' items that only share a word with the regex.

### 2026-12-30T02:56:41Z · @conductor

Report filed, status not changed to done: issuectl close openblocks-crafting-materials-2: Error: validation: issue openblocks-crafting-materials-2 already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-30T02:42:53Z · @conductor

crane_magnet, line, map_controller: item file, item model and recipe written; their recipe scenarios pass in the game
