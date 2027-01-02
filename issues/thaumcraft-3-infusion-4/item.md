---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be2-content-altar
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-infusion-2', '@thaumcraft-3-infusion-3', '@thaumcraft-3-textures-6', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Infusion altar and arcane stone: content

Arcane Stone Block as a cube, the altar as one block with a part 1-4 and the sides of each; every part drops an arcane stone block; no altar item. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~100k tokens.
Covers: infusion_altar, arcane_stone_block
Read first: spec Infusion Altar block entity
Java: BlockInfusionWorkbench:31-84
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/infusion_altar.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/infusion_altar.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/infusion_altar.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/arcane_stone_block.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_stone_block.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/arcane_stone_block.json

## Comments

### 2026-12-28T07:06:56Z · @content-author

[content-author] done: Arcane Stone Block as a cube and the infusion altar as one block with part 1-4, each with the original's faces; every part drops an arcane stone block; the altar has no item. Both are clean in contract-check; no scenario was played.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_stone_block.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/infusion_altar.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/infusion_altar.json, mods/thaumrust_3/content/data/minecraft/tags/block/mineable/pickaxe.json, mods/thaumrust_3/content/data/minecraft/tags/block/beacon_base_blocks.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/infusion_altar.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_stone_block.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/infusion_altar.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/infusion_altar_2.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/infusion_altar_3.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/infusion_altar_4.json, mods/thaumrust_3/content/assets/thaumrust_3/items/infusion_altar.json (deleted: no altar item)
STATUS: done. COUNTS: blocks 2, items 1 (arcane_stone_block), recipes 0 (the arcane stone recipe already existed), loot tables 2 (1 changed), lang keys 2 (already there). CHECK: make check-mods MOD=thaumrust_3 pass. contract-check OWNER=content-author reports nothing for these two blocks; it still exits 1 on magic_mirror and sounds, which are not in this ticket (follow_ups). MISSING: none. NOT RUN: the scenarios, level 1 included, and the look in game. For the hooks: the altar's state property is `part`, an enum of "1" north-west (default, holds the block entity), "2" north-east, "3" south-west, "4" south-east. Hardness 4, explosion_resistance 60 (setResistance(100) * 3 / 5), stone sounds, needs a pickaxe. infusion_altar_top.png is 32x32 with sprites 48-51 as quarters, so each part's model takes its quarter by uv; the bottom's v is flipped so the four quarters join as I expect the original's to, to be confirmed in game. Only the arcane stone block is in beacon_base_blocks.

## Resolution

### 2026-12-28T07:06:56Z · @conductor

Arcane Stone Block as a cube and the infusion altar as one block with part 1-4, each with the original's faces; every part drops an arcane stone block; the altar has no item. Both are clean in contrac
