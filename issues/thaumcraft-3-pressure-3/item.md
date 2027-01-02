---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-content-devices
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-pressure', '@thaumcraft-3-pressure-2', '@thaumcraft-3-textures', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Pressure plate and bellows: content

Blocks, item models and loot tables: the thin plate up and pressed, the bellows from bellows.png turned four ways. The plate cannot be broken by strangers (hardness by owner). Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. No recipes here: the o3-recipes-* tickets write them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~100k tokens.
Covers: arcane_pressure_plate, arcane_bellows
Read first: spec Arcane Pressure Plate block entity, Arcane Bellows block entity
Java: BlockWoodenDevice:47-93, BlockWoodenDevice:127-183
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/arcane_pressure_plate.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_pressure_plate.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/arcane_pressure_plate.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/arcane_bellows.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_bellows.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/arcane_bellows.json

## Comments

### 2026-12-28T05:26:05Z · @content-author

[content-author] done: Arcane pressure plate (3 settings, up and pressed) and arcane bellows (original model, 4 facings) authored; check-mods passes. contract-check cannot verify either block's faces (asset-map.json archive lookup), and the plate's three sprites do not exist yet. No scenario played.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_bellows.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_pressure_plate.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/arcane_bellows.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/arcane_pressure_plate.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_bellows.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_pressure_plate_1.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_pressure_plate_2.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_pressure_plate_pressed.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_pressure_plate_1_pressed.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_pressure_plate_2_pressed.json, mods/thaumrust_3/content/data/minecraft/tags/block/mineable/axe.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
COUNTS: 2 blocks, 2 block items, 0 recipes, 2 loot tables and 2 lang keys (both already generated, unchanged). CHECK: make check-mods MOD=thaumrust_3 pass; it does not report the missing plate textures. contract-check: 12 lines left for these blocks, all 'no bellows.png / ss_core.png in the archives of asset-map.json'. MISSING: the plate's textures (follow_up).
For the code tickets: plate states are powered=true|false and setting=0|1|2 (string enum), default powered=false,setting=0. Bellows state is facing=north|east|south|west, default north, nozzle toward facing; the glue must set it on placing. Both use the glass template, which has no plate behaviour: the glue does all sensing and redstone.
Bellows model: ModelBellows + TileBellowsRenderer at rest (inflation 1.0), UVs worked out by hand from the box layout on the 128x64 sheet; not yet seen in game. Its particle is the whole sheet, not ss_core #68.
Plate: hardness -1, resistance 999 (allow_warded_stone on). Explosion resistance of the bellows is 6 (Java setResistance 10). The axe tag is my choice: the Java sets no harvest level, the block's wooden sound suggests wood.

## Resolution

### 2026-12-28T05:26:05Z · @conductor

Arcane pressure plate (3 settings, up and pressed) and arcane bellows (original model, 4 facings) authored; check-mods passes. contract-check cannot verify either block's faces (asset-map.json archive
