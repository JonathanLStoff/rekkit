---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:base-materials-content-1
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-contracts-gliderwing', '@openblocks-contracts-b']
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Crafting materials data (1): gliderwing, beam, crane_engine

For each name, its three data files: the item file (plain item, max stack 64, creative tab tabOpenBlocks, sprite named after the meta), its item model (the sprite comes from the asset map, not a texture file here), and its recipe (the shape, result count and ingredients of the spec's table, with c: tags and vanilla ids). The `**/<name>.json` entries stand for those three files of one name. A plain item has no behaviour, so no code ticket. Done: each file is valid JSON, the recipes match the contract scenarios, make check-mods MOD=openblocks is clean.

Size: ~80k tokens.
Covers: gliderwing, beam, crane_engine
Read first: spec The eleven materials (one id each), Tags and vanilla names
Java: MetasGeneric:14-169
Files: mods/openblocks/content/**/gliderwing.json, mods/openblocks/content/**/beam.json, mods/openblocks/content/**/crane_engine.json

## Comments

### 2026-12-30T02:43:01Z · @content-author

[content-author] done: gliderwing, beam, crane_engine: item file, item model and recipe written; their recipe scenarios pass in the game
Files: mods/openblocks/content/data/openblocks/horizon/item/gliderwing.json, mods/openblocks/content/data/openblocks/recipe/gliderwing.json, mods/openblocks/content/assets/openblocks/items/gliderwing.json, mods/openblocks/content/assets/openblocks/models/item/gliderwing.json, mods/openblocks/content/data/openblocks/horizon/item/beam.json, mods/openblocks/content/data/openblocks/recipe/beam.json, mods/openblocks/content/assets/openblocks/items/beam.json, mods/openblocks/content/assets/openblocks/models/item/beam.json, mods/openblocks/content/data/openblocks/horizon/item/crane_engine.json, mods/openblocks/content/data/openblocks/recipe/crane_engine.json, mods/openblocks/content/assets/openblocks/items/crane_engine.json, mods/openblocks/content/assets/openblocks/models/item/crane_engine.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
Shapes for later agents: item file = template minecraft:iron_ingot + max_stack_size + rarity (no behaviour comes with that template); recipe = one minecraft:crafting_shaped file named after the item, tags as "#c:..."; models, items/ and the creative tab come from `make content-gen`. Where the original lists a second, mirrored shape there is one recipe file: the game matches a shaped recipe's mirror image itself, and the 'shape two' scenarios of beam and crane_magnet pass that way. The creative tab file (horizon/creative_tab/openblocks.json) is written by content-gen, which the brief says to run, not by hand. TEST: make check-mods MOD=openblocks clean; contract-check OWNER=content-author names none of the eleven materials (it still fails for blocks of later groups). PLAYED: try.py run materials1 on a build with all eleven items, 51 scenarios, 6 failed: 3 need items of later groups (guide, pedometer, tank), 1 a recipe of the glider group, 2 are contract mistakes in pointer.json and sketching_pencil.json (reported under -4). Every recipe scenario of the eleven materials passes.

### 2026-12-30T02:56:49Z · @content-author

[content-author] done: gliderwing, beam, crane_engine: item file, item model and recipe written; all their level 1 and 4 scenarios pass in the game
Files: mods/openblocks/content/data/openblocks/horizon/item/gliderwing.json, mods/openblocks/content/data/openblocks/recipe/gliderwing.json, mods/openblocks/content/assets/openblocks/items/gliderwing.json, mods/openblocks/content/assets/openblocks/models/item/gliderwing.json, mods/openblocks/content/data/openblocks/horizon/item/beam.json, mods/openblocks/content/data/openblocks/recipe/beam.json, mods/openblocks/content/assets/openblocks/items/beam.json, mods/openblocks/content/assets/openblocks/models/item/beam.json, mods/openblocks/content/data/openblocks/horizon/item/crane_engine.json, mods/openblocks/content/data/openblocks/recipe/crane_engine.json, mods/openblocks/content/assets/openblocks/items/crane_engine.json, mods/openblocks/content/assets/openblocks/models/item/crane_engine.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
Shapes for later agents: item file = template minecraft:iron_ingot + max_stack_size + rarity (no behaviour comes with that template); recipe = one minecraft:crafting_shaped file named after the item, tags as "#c:..."; models, items/ and the creative tab come from `make content-gen`. Where the original lists a second, mirrored shape there is one recipe file: the game matches a shaped recipe's mirror image itself, and the 'shape two' scenarios of beam and crane_magnet pass that way. The creative tab file (horizon/creative_tab/openblocks.json) is written by content-gen, which the brief says to run, not by hand. TEST: make check-mods MOD=openblocks was clean with all eleven materials in; it fails now on assets/openblocks/sounds/BWV565.ogg (capitals in a resource path), a file another agent added since; contract-check OWNER=content-author names none of the eleven materials (it still fails for blocks of later groups). PLAYED (try.py runs materials2 and materials4): of the eleven contracts' 50 scenarios 47 pass; the 3 not played are the pointer's use on a cannon (levels 2 and 3), which need the cannon. The other failures of those runs are scenarios of later groups' items that only share a word with the regex.

### 2026-12-30T02:56:50Z · @conductor

Report filed, status not changed to done: issuectl close openblocks-crafting-materials: Error: validation: issue openblocks-crafting-materials already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-30T02:43:01Z · @conductor

gliderwing, beam, crane_engine: item file, item model and recipe written; their recipe scenarios pass in the game
