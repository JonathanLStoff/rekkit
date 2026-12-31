---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-content-clusters-b
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crystal', '@thaumcraft-3-crystal-2', '@thaumcraft-3-textures-2', '@thaumcraft-3-crystal-5']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Crystal clusters B: content

Blocks on any of six sides with one shared cluster model of five crystals from crystal.png, tinted by colour (one of each in the mixed cluster), light, shard drops. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. No recipes here: the o3-recipes-* tickets write them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~90k tokens.
Covers: earth_crystal_cluster, vis_crystal_cluster, mixed_crystal_cluster
Read first: spec Crystal cluster block entities
Java: BlockCrystal:57-76, BlockCrystal:100-131
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/earth_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/vis_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/mixed_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/earth_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/vis_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/mixed_crystal_cluster.json

## Comments

### 2026-12-28T06:28:54Z · @content-author

[content-author] done: Earth, vis and mixed crystal clusters: content written on the shared five-crystal model and check-mods passes. contract-check still reports 18 face lines for them (crystal.png not found in the archives), the same as for the finished air/fire/water clusters. No scenario was run.
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/earth_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/vis_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/mixed_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/earth_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/vis_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/mixed_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/items/earth_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/items/vis_crystal_cluster.json, mods/thaumrust_3/content/assets/thaumrust_3/items/mixed_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/earth_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/vis_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/mixed_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
COUNTS: 3 blocks, 3 block items, 0 recipes (o3-recipes-* own them), 3 loot tables and 3 lang keys (already generated, correct, unchanged). CHECK: make check-mods MOD=thaumrust_3 pass; make contract-check OWNER=content-author FAILS: 367 problems mod-wide, of which 18 are on these three blocks (6 faces each, 'no thaumcraft/resources/crystal.png in the archives of asset-map.json'); no shape, facing or missing-block line is left for them. MISSING: none. Block, blockstate and model follow air_crystal_cluster (be1-content-clusters-a). Values from BlockCrystal's constructor: hardness 0.7, resistance 0.6 (1.0 * 3 / 5), light 6 (0.4 * 15). Sounds are minecraft:glass like the first three; the original has its own 'crystal' step sound. Item tints are each channel * 255 / 220 capped at 255, which reproduces the air and fire values; mixed is vis, air, fire, water, earth for tintindex 0-4. The ticket text says 'shard drops', but BlockCrystal#getBlockDropped gives shards only for meta 6 (the crystal core); metas 3-5 drop themselves, as the contract scenarios expect, so the loot tables drop the cluster. Level 1 scenarios were not run.

## Resolution

### 2026-12-28T06:28:54Z · @conductor

Earth, vis and mixed crystal clusters: content written on the shared five-crystal model and check-mods passes. contract-check still reports 18 face lines for them (crystal.png not found in the archive
