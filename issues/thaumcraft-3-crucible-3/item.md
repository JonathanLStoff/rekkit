---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-content-crucible
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crucible', '@thaumcraft-3-crucible-2', '@thaumcraft-3-textures', '@tc3-gate-contracts-merged']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Crucible and alembic: content

Blocks, models, item models and loot tables. The crucible is a hollow cauldron with its fluid drawn by code; the alembic is ModelAlembic with alembic.png. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. No recipes here: the o3-recipes-* tickets write them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~100k tokens.
Covers: crucible, arcane_alembic
Read first: spec Crucible block entity, Arcane Alembic block entity
Java: BlockCrucible:80-117
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/crucible.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/crucible.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/crucible.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/arcane_alembic.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_alembic.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/arcane_alembic.json

## Comments

### 2026-12-28T04:51:54Z · @content-author

[content-author] done: Crucible and arcane alembic content written: hollow crucible model, ModelAlembic's five boxes with four facings, block data with the Java's shapes. Checks list nothing for either block, but the crucible will show missing textures until six ss_core tiles are sliced, and nothing has been seen in game yet.
Files: mods/thaumrust_3/content/assets/thaumrust_3/models/block/crucible.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/crucible.json, mods/thaumrust_3/content/assets/thaumrust_3/items/crucible.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_alembic.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/arcane_alembic.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/crucible.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_alembic.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json, mods/thaumrust_3/content/data/minecraft/tags/block/mineable/pickaxe.json
STATUS: done. COUNTS: 2 blocks, 2 block items, 0 recipes (other tickets), 2 loot tables (already generated, unchanged), 2 lang keys (already there). CHECK: make check-mods MOD=thaumrust_3 pass. It does not catch the missing crucible textures. make contract-check OWNER=content-author lists nothing for crucible or arcane_alembic, but exits 1 on a thaumrust_3:sounds scenario (see follow_up). NOT RUN: no scenario was played, including the level 1 alembic placement one, and neither model has been seen rendered; UVs and facings were worked out from the Java. MISSING: none.
Values: hardness 3, resistance 17*3/5 = 10.2, metal sound, needs a pickaxe (iron material; both added to the shared mineable/pickaxe tag).
Crucible: outer cube plus BlockCrucibleRenderer's inner planes (0.123 in, floor at 0.25). Collision is the hollow cauldron of BlockCrucible:99-112 (floor to 0.3125, walls to 0.85), outline a full cube. The item is a separate model because the original's inventory top is tile 12, not 9.
Alembic for native code: the block has the state 'facing' (north/east/south/west, default north) = the side the crucible is on. Native placement must set it, and refuse placement away from a crucible. The model reaches over the crucible's rim as the original does. Its contents (ss_world.png tile 18, x/z 0.275-0.725, from y 0.25 up to 0.5625 high by amount/16, aspect colour) are drawn by code, as is the crucible's fluid.
The contract says facing none for the alembic while its L4 placement scenario expects facing south; the blockstate follows the scenario and the Java, and contract-check does not object.

## Resolution

### 2026-12-28T04:51:54Z · @conductor

Crucible and arcane alembic content written: hollow crucible model, ModelAlembic's five boxes with four facings, block data with the Java's shapes. Checks list nothing for either block, but the crucib
