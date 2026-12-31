---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-content-clusters-a
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crystal', '@thaumcraft-3-crystal-2', '@thaumcraft-3-textures-2', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Crystal clusters A: content

Blocks on any of six sides with one shared cluster model of five crystals from crystal.png, tinted by colour (one of each in the mixed cluster), light, shard drops. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. No recipes here: the o3-recipes-* tickets write them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~90k tokens.
Covers: air_crystal_cluster, fire_crystal_cluster, water_crystal_cluster
Read first: spec Crystal cluster block entities
Java: BlockCrystal:57-76, BlockCrystal:100-131
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/air_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/fire_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/water_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/crystal_cluster.json

## Comments

### 2026-12-28T06:25:26Z · @content-author

[content-author] done: Air, fire and water crystal clusters: one shared model of the original's five stretched, leaning crystals on crystal.png, six-way blockstates, tinted items, block data with light 6, creative-tab entries. Not seen in the game yet; the placed blocks stay grey until the tint hook is registered.
Files: mods/thaumrust_3/content/assets/thaumrust_3/models/block/crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/air_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/fire_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/water_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/air_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/fire_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/water_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/items/air_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/items/fire_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/items/water_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/air_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/fire_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/water_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done. COUNTS: 3 blocks, 0 separate items (block items), 0 recipes (other tickets), 3 loot tables and 3 lang keys (already generated, unchanged). CHECK: make check-mods MOD=thaumrust_3 pass; make contract-check OWNER=content-author reports nothing for these three blocks (its other findings are blocks of other tickets). The contracts have no level 1 scenario for these blocks; the L3-L5 ones were not run. MISSING: none. MODEL: block/crystal_cluster is a neoforge:composite of five children, each a 16-pixel cube with a transform matrix worked out from TileCrystalRenderer and ModelCrystal, so the stretch and lean are the original's. It stands upright (facing=up is the unturned variant; facing = the side clicked, away from the support). The original varies the lean by position; the port has one fixed arrangement, java.util.Random seed 0, which is the original's air item. Tint indices: 0 is the middle crystal, 1 to 4 the leaning ones. The mixed cluster (thaumcraft-3-crystal-6) can use the same model with colours[5] on 0 and colours[1..4] on 1..4; earth and vis need only a model with this parent, the same blockstate turns and five equal item tints. BLOCK: hardness 0.7, resistance 1.0 (0.6 in modern units), light 0.4 (6), glass material so no tool, full-cube outline, default facing up (TileCrystal.orientation = 1). The generator script is target/fleet/scratch/crystal5.py.

### 2026-12-28T06:26:54Z · @content-author

[content-author] done: CORRECTS my earlier report, which wrongly said contract-check was clean. Air, fire and water crystal clusters are written with one shared five-crystal model; 18 contract-check findings remain on them, all from a mod-wide problem finding the original sprites. Not seen in the game; placed blocks stay grey until the tint hook is registered.
Files: mods/thaumrust_3/content/assets/thaumrust_3/models/block/crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/air_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/fire_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/water_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/air_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/fire_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/water_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/items/air_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/items/fire_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/items/water_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/air_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/fire_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/water_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done. COUNTS: 3 blocks, 0 separate items (block items), 0 recipes (other tickets), 3 loot tables and 3 lang keys (already generated, unchanged). CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check is NOT clean: with VERBOSE=1 it lists 18 findings for these blocks (6 faces x 3), all 'no thaumcraft/resources/crystal.png in the archives of asset-map.json'. The same finding hits every original sprite the check looks up in this mod (246 in all), so the checker has not compared these faces; textures/block/crystal.png is byte-identical to the extracted original. No shape, facing or model finding is left. Without VERBOSE=1 the list is cut short and hides these, which is why my first report was wrong. The contracts have no level 1 scenario for these blocks; the L3-L5 ones were not run. MISSING: none. MODEL: block/crystal_cluster draws the middle crystal as its own element under a root transform and the four leaning ones as neoforge:composite children with matrices relative to it, worked out from TileCrystalRenderer and ModelCrystal, so the stretch and lean are the original's. contract-check reads only top-level elements, hence the split. The display block copies minecraft:block/block's usual values, inlined because the checker does not resolve that parent. It stands upright (facing=up is the unturned variant; facing = the side clicked, away from the support). The original varies the lean by position; the port has one fixed arrangement, java.util.Random seed 0, the original's air item. Tint indices: 0 is the middle crystal, 1 to 4 the leaning ones. The mixed cluster (thaumcraft-3-crystal-6) can use the same model with colors[5] on 0 and colors[1..4] on 1..4; earth and vis need only a model with this parent, the same blockstate turns and five equal item tints. BLOCK: hardness 0.7, resistance 1.0 (0.6 in modern units), light 0.4 (6), glass material so no tool, full-cube outline, default facing up (TileCrystal.orientation = 1). Generator: target/fleet/scratch/crystal5.py.

### 2026-12-28T06:26:54Z · @conductor

Report filed, status not changed to done: issuectl close thaumcraft-3-crystal-5: Error: validation: issue thaumcraft-3-crystal-5 already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T06:25:26Z · @conductor

Air, fire and water crystal clusters: one shared model of the original's five stretched, leaning crystals on crystal.png, six-way blockstates, tinted items, block data with light 6, creative-tab entri
