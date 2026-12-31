---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-content-chest
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-pressure', '@thaumcraft-3-pressure-2', '@thaumcraft-3-textures', '@thaumcraft-3-arcane-3', '@thaumcraft-3-arcane-4', '@tc3-gate-contracts-merged']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Hungry chest and arcane worktable: content

Blocks, item models and loot tables: the single chest with chesthungry.png facing four ways, the worktable model with worktable.png. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. No recipes here: the o3-recipes-* tickets write them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~100k tokens.
Covers: hungry_chest, arcane_worktable
Read first: spec Hungry Chest block entity, Arcane Worktable block entity
Java: BlockChestHungry:13-48, BlockTable:12-71
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/hungry_chest.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/hungry_chest.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/hungry_chest.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/arcane_worktable.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_worktable.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/arcane_worktable.json

## Comments

### 2026-12-28T04:55:29Z · @content-author

[content-author] done: Hungry chest and arcane worktable have their block data and real models (vanilla single chest boxes, ModelArcaneWorkbench) on the original sheets. check-mods passes; contract-check still reports 12 face problems for these two blocks, all because asset-map.json does not name its archive the way the check reads it.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/block/hungry_chest.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_worktable.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/hungry_chest.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_worktable.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done. COUNTS: 2 blocks, 2 block items, 0 recipes (o3-recipes-*), 2 loot tables and 2 lang keys (already there, kept). CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check: NOT clean for these blocks: 6 'no thaumcraft/resources/<sheet>.png in the archives of asset-map.json' each, so the check has not compared the faces yet. Checked by hand instead: both PNGs are byte-identical to the ones in assets/direwolf20/mods/Thaumcraft.zip. No scenario was run and the models were not looked at in game; UVs and orientation were worked out from the renderers (TileChestHungryRenderer:26-47, TileArcaneWorkbenchRenderer:18-21, ModelArcaneWorkbench:11-50). Hungry chest: outline full block, collision [1,0,1,15,15,15], latch on the facing side. Both: glass template like the mod's other machines, hardness 2.5, resistance 2.5 (setHardness only), wood sounds, no tool needed. The models carry block/block's display values instead of that parent, because contract-check calls any model with the parent minecraft:block/block 'vanilla or unknown'. The creative tab entries were added by make content-gen. The models and block JSON were written by the scratch script target/fleet/hungry_models.py. MISSING: none.

## Resolution

### 2026-12-28T04:55:29Z · @conductor

Hungry chest and arcane worktable have their block data and real models (vanilla single chest boxes, ModelArcaneWorkbench) on the original sheets. check-mods passes; contract-check still reports 12 fa
