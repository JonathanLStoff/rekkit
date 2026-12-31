---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3
labels:
- step:5
- mod:thaumrust_3
- role:content-author
- ticket
- needs-split
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: atlas entries, names and tags left over

Open ends the other tickets left; each one's detail is in issues/<name>/item.md. Some may be done already: check first, with one search each.
- add the 16 warded stones to minecraft:mineable/pickaxe (thaumcraft-3-add-15)
- add minecraft:particle/flame and minecraft:particle/lava to the block atlas for the Wand of Fire (thaumcraft-3-add-16)
- aura node textures in the block atlas (aura_1, aura_2, aura_3, pure, chaos, aura_lock, sparkle) (thaumcraft-3-aura-11)
- name for the attribute thaumrust_3:air_speed in en_us.json (thaumcraft-3-name-6)
- put jar_liquid in a block atlas and use it for the jar of essentia item (thaumcraft-3-put)
- cinderpearl: set replaceable false once check-mods allows it (cinderpearl-set-replaceable)
- flux_goo: the original's gore step sound (flux-goo-originals)
- shimmerleaf: poppy template may shift the plant within its cell (shimmerleaf-poppy-template)
- confirm the arcane pressure plate's material in BlockWoodenDevice (thaumcraft-3-confirm-13)
The original's Java decides what is right.
Done: every line is true or answered in your report; cargo test --locked passes in both crates; `make check-mods MOD=thaumrust_3` passes.

Also:
- Put `{"type": "thaumrust_3:not_flat"}` first in the "placement" list of worldgen/placed_feature/{cinderpearl_patch,ore_cinnabar,ore_amber,ore_infused_stone}.json: the native side of flat worlds is done and counts on it.
- amber_block and amber_bricks: `"redstone_conductor": true` in the block's properties (BlockCosmeticOpaque:67-69); check-mods accepts it now.
- crystal_core: `"render_shape": "ENTITYBLOCK_ANIMATED"` in properties in place of the empty model crystal_core_world, if that draws the item and the breaking particles right.

## Comments

### 2026-12-28T18:06:24Z · @content-author

[content-author] partial: Most lines done and check-mods passes; open: six aura sheets not in the block atlas, flame/lava atlas refused by check-mods, gore sound, and two hooks tests that fail on the new not_flat placement.
Files: mods/thaumrust_3/content/data/thaumrust_3/worldgen/placed_feature/cinderpearl_patch.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/placed_feature/ore_cinnabar.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/placed_feature/ore_amber.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/placed_feature/ore_infused_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/amber_block.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/amber_bricks.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/crystal_core.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/cinderpearl.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/shimmerleaf.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/crystal_core.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/crystal_core_world.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/jar_of_essentia_liquid.json, mods/thaumrust_3/content/assets/thaumrust_3/lang/en_us.json, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/sparkle.png, mods/thaumrust_3/asset-map.json
STATUS: partial
COUNTS: 5 blocks changed, 0 items, 0 recipes, 0 loot tables, 1 lang key
CHECK: make check-mods MOD=thaumrust_3 pass. cargo test --locked: main crate passes; hooks 465 pass, 2 FAIL (see follow_up). contract-check OWNER=content-author: 37 problems, not worked here and not compared with the count before this ticket; none names crystal_core or amber. Those on cinderpearl and shimmerleaf (cross model 'draws nothing' on each face) concern models this ticket did not change; the one on jar_of_essentia (icon) is an item drawn by a native special model.
Nothing was looked at in game.

LINE BY LINE
- warded stones in mineable/pickaxe: were there already, all 16.
- flame and lava in the block atlas: NOT done. I wrote content/assets/minecraft/atlases/blocks.json; check-mods refuses it ('file outside owned namespaces'), so I removed it. The scorches stay embers.
- aura node textures: sparkle done (block/sparkle.png, 128x32, joined from the four original cells in textures/particle, with an asset-map entry). aura_1, aura_2, aura_3, pure, chaos, aura_lock NOT done: moving the files needed an approval this session could not get.
- attribute name air_speed: done.
- jar_liquid: the texture was in textures/block already; the jar item's liquid model now uses it.
- cinderpearl: replaceable false.
- flux_goo gore sound: NOT done. BlockFluxGoo:21 and CustomStepSound:8-14 ask for 'thaumcraft.gore'; the mod has no gore sound file and asset-map names none. I could not list the original archive. Stays minecraft:slime_block.
- shimmerleaf: template now minecraft:dead_bush, which the cinderpearl already uses, with replaceable false, so it should stand centred (vanilla gives the poppy an offset and the dead bush none; from knowledge of vanilla, not checked in Horizon's data). The native Plant part decides the soil, so it does not gain sand.
- arcane pressure plate: BlockWoodenDevice:19 is material agi.d, wood; the axe tag is right.
- not_flat first in the four placed features; redstone_conductor on both amber blocks: done.
- crystal_core: render_shape ENTITYBLOCK_ANIMATED; the blockstate points at block/crystal_core, which the item uses too and whose particle texture is the same block/crystal; crystal_core_world.json deleted.
Beyond the ticket: ignited_by_lava false on cinderpearl and shimmerleaf (BlockCustomPlant:17 is the plants material, which does not burn; the dead bush template does). asset-map.json and textures/ are outside this role's usual paths; the aura line's issue asks for both.
MISSING: gore sound (no file)

### 2026-12-28T18:08:11Z · @content-author

[content-author] partial: Tests and check-mods pass. Still open: six aura sheets (the file move needs a person's approval), the flame/lava atlas (check-mods refuses it) and the gore sound (no file).
Files: mods/thaumrust_3/content/data/thaumrust_3/worldgen/placed_feature/cinderpearl_patch.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/placed_feature/ore_cinnabar.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/placed_feature/ore_amber.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/placed_feature/ore_infused_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/amber_block.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/amber_bricks.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/crystal_core.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/cinderpearl.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/shimmerleaf.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/crystal_core.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/crystal_core_world.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/jar_of_essentia_liquid.json, mods/thaumrust_3/content/assets/thaumrust_3/lang/en_us.json, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/sparkle.png, mods/thaumrust_3/asset-map.json
STATUS: partial
COUNTS: 5 blocks changed, 0 items, 0 recipes, 0 loot tables, 1 lang key (all from the earlier run; this run changed no mod file by hand, it only re-ran content-gen and the checks)
CHECK: make check-mods MOD=thaumrust_3 pass. cargo test --locked passes in both crates (main 1008 unit tests, hooks 480; one ignored in each); the two hooks tests that failed on not_flat before now pass. contract-check OWNER=content-author FAILS with 37 problems, the same number as the earlier run; not worked here. Thirty are the 'draws nothing' faces of five plants and lights (cinderpearl, shimmerleaf, both saplings, nitor); the rest are arcane_alembic, crucible, infernal_furnace, infusion_altar, jar_of_essentia (icon), the Node Magnet multiblock and one sounds scenario with no expect step.
Nothing was looked at in game.

OPEN
- aura_1, aura_2, aura_3, pure, chaos, aura_lock: still in textures/particle. This run tried mv twice (with -n, then plain); both were refused because the command needs a person's approval. I did not copy them by another route. aura_render.rs:41-83 already samples thaumrust_3:block/<name>, so those layers cannot show until the files are in textures/block. No json or rs file in the mod other than asset-map.json names the particle paths.
- flame and lava in the block atlas: check-mods refused content/assets/minecraft/atlases/blocks.json ('file outside owned namespaces'), and the earlier run removed it. The scorches stay embers.
- flux_goo gore step sound: BlockFluxGoo:21 and CustomStepSound:8-14 ask for 'thaumcraft.gore'; asset-map names no gore file and the original archive was not listed. Stays minecraft:slime_block.

DONE OR ANSWERED (earlier run)
- all 16 warded stones were in mineable/pickaxe already; attribute name air_speed; jar_liquid used by the jar item's liquid model; cinderpearl replaceable false; not_flat first in the four placed features; redstone_conductor on both amber blocks; block/sparkle.png.
- shimmerleaf: template now minecraft:dead_bush, replaceable false, so it should stand centred (from knowledge of vanilla, not checked in Horizon's data).
- arcane pressure plate: BlockWoodenDevice:19 is material agi.d, wood; the axe tag is right.
- crystal_core: render_shape ENTITYBLOCK_ANIMATED; the blockstate points at block/crystal_core; crystal_core_world.json deleted. Item and breaking particles not seen in game.
- Beyond the ticket: ignited_by_lava false on cinderpearl and shimmerleaf (BlockCustomPlant:17). asset-map.json and textures/ are outside this role's usual paths; the aura issue asks for both.
MISSING: gore sound (no file)

### 2026-12-28T18:08:11Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-28T18:15:20Z · @conductor

All but three lines done; the aura sheets and the flame sprites went to tc3-aura-sheets, the gore sound too.
