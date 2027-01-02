---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-content-furnace
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-infernal', '@thaumcraft-3-infernal-2', '@tc3-gate-contracts-merged']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Infernal furnace: content

The block with its part states 0-10, the shapes, light and the connected faces of each part. It has no item and no recipe; its parts drop what they were made from (the multiblock ticket restores them). Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~100k tokens.
Covers: infernal_furnace
Read first: spec Infernal Furnace block entity, Infernal furnace
Java: BlockArcaneFurnace:13-63, BlockArcaneFurnace:198-314
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/infernal_furnace.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/infernal_furnace.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/infernal_furnace.json

## Comments

### 2026-12-28T04:06:26Z · @content-author

[content-author] done: Infernal furnace content written: one block with 132 states (part 0-10, level, front), 63 models, light, shapes, drops and pickaxe tag. check-mods passes; no scenario has been played and the textures do not exist yet.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/block/infernal_furnace.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/infernal_furnace.json, mods/thaumrust_3/content/data/minecraft/tags/block/mineable/pickaxe.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/infernal_furnace.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/infernal_furnace.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/infernal_furnace_*.json, mods/thaumrust_3/content/assets/thaumrust_3/items/infernal_furnace.json (deleted: it has no item)
STATUS: done
COUNTS: 1 block, 0 items, 0 recipes, 1 loot table, 1 lang key (already there)
CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check OWNER=content-author still exits 1 on two lines, neither about this block's shape, facing, faces or sprites: "multiblock 'Infernal Furnace': 'build'" (contract A's report already named it as coming from the outline) and the sounds scenario with no expect step.
STATES FOR THE MULTIBLOCK AND SMELTING TICKETS: part = Java meta '0'..'10' (0 heart, 1-9 row by row from the north-west in each layer, 10 bars); level = top|middle|bottom (the Java's calculateLevel); front = north|east|south|west, the side of the whole furnace the bars are on. Set the same front on all 26 blocks, or the grate faces do not connect. Default: part 0, level middle, front north. The result flies out toward front.
VALUES: hardness 10, resistance 999*3/5 = 599.4, light 13 for parts 0 and 10, else 3 (0.2F). Part 0 outline and collision are 4 pixels high, drawn as a full cube. Part 10 has a full outline and collision only in the half next to the heart. Loot: 1,3,7,9 nether bricks; 2,4,5,6,8 obsidian; 10 iron bars; 0 nothing.
The models, states, shapes and loot come from target/fleet/progress/gen_infernal_content.py, which runs the Java's face rule over the 3x3x3.
MISSING: textures (follow_up). NOT TESTED: nothing loaded or played in game; the level 1 look has not been seen.

## Resolution

### 2026-12-28T04:06:26Z · @conductor

Infernal furnace content written: one block with 132 states (part 0-10, level, front), 63 models, light, shapes, drops and pickaxe tag. check-mods passes; no scenario has been played and the textures
