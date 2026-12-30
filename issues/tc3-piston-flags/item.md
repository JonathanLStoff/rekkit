---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:content-author
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: blocks a piston cannot move

# thaumrust_3: blocks a piston cannot move

`tc3-washed-away` gave the candles and nitor `"push_reaction": "POPPED"` (material circuits). Two rules of 1.4.7 are still missing:

- `BlockArcaneDoor:330-332` and `BlockWarded:92-94` return 2 (cannot be moved): the arcane door and the 16 warded stones, and warded glass if it is the same class.
- 1.4.7's piston does not extend against any block with a tile entity, whatever its material or flag (vanilla `BlockPistonBase.canPushBlock` ends in "no tile entity"; from the conductor's memory of vanilla, no source here). So nitor (`BlockNitor` is a container block) and the wooden devices (bellows, ear, pressure plate, bore base, bore: `BlockWoodenDevice:545-547` returns 1, which only counts without a tile entity) stay in place and stop the piston.

Do: `"push_reaction": "IMMOVEABLE"` for the arcane door, the warded blocks, nitor and the wooden devices that have a tile entity in the original. The candles stay POPPED. Look through the mod's other blocks that had a tile entity in the original (jar, crucible, mirror, chest, altar, capacitor, core, alembic, levitator, hole, table, furnace...): where our block's template or lack of a block entity would let a piston move or break it, set the same. List them in the report's notes.

Acceptance: `make check-mods MOD=thaumrust_3 COMPLETE=1`, `make contract-check MOD=thaumrust_3 OWNER=content-author` and `make agent-gate MOD=thaumrust_3` pass; the report writes out one contract scenario (a powered piston facing nitor and one facing the arcane door do not extend) as a follow_up, plain JSON in `why`, beginning with {"name":.

owns: mods/thaumrust_3/content/data/thaumrust_3/horizon/block

## Comments

### 2026-12-28T22:39:54Z · @content-author

[content-author] done: 61 blocks are IMMOVEABLE to pistons (arcane door, warded stones and glass, nitor and the other blocks with a tile entity in the original); the candles stay POPPED.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/block/air_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_alembic.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_bellows.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_bore.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_bore_base.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_door.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_ear.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_levitator.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_pressure_plate.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_worktable.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/black_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/black_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/blue_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/blue_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/brain_in_a_jar.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/brown_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/brown_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/crucible.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/crystal_capacitor.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/crystal_core.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/cyan_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/cyan_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/earth_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/empty_space.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/fire_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/gray_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/gray_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/green_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/green_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/hungry_chest.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/infernal_furnace.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/infusion_altar.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/light_blue_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/light_blue_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/light_gray_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/light_gray_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/lime_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/lime_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/magenta_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/magenta_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/magic_mirror.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/mixed_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/nitor.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/orange_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/orange_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/pink_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/pink_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/purple_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/purple_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/red_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/red_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/research_table.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/table.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/vis_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/warded_glass.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/warded_jar.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/water_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/white_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/white_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/yellow_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/yellow_warded_stone.json
COUNTS: 61 block JSONs changed; items, recipes, loot tables, lang keys 0.
CHECK: content-gen (0 written), check-mods COMPLETE=1, contract-check OWNER=content-author and agent-gate all pass. No piston was tried in game.
MISSING: none.
Named by the ticket: arcane_door, 16 *_warded_stone (BlockWarded), warded_glass (BlockCosmeticOpaque metadata 2: another class, without the q_ override, but it has a TileOwned), nitor, arcane_bellows, arcane_ear, arcane_pressure_plate, arcane_bore_base, arcane_bore.
Others with a tile entity in the original, set too: warded_jar, brain_in_a_jar (BlockJar:31-37); crucible, arcane_alembic (BlockCrucible:140-144); magic_mirror (BlockMirror:36); hungry_chest (BlockChestHungry:116); infusion_altar (BlockInfusionWorkbench:87); infernal_furnace (BlockArcaneFurnace:317); crystal_capacitor, crystal_core and the 6 *_crystal_cluster (BlockCrystal:86-92); arcane_levitator (BlockLifter:93); empty_space (BlockHole:62); table, research_table, arcane_worktable (BlockTable:35-41); 16 *_marker (BlockMarker:36).
Left alone: amber_block and amber_bricks (metadata 0 and 1 of BlockCosmeticOpaque: no tile entity).
The flag was set on all of these without checking which already have a block entity in our port. The no-tile-entity rule itself is the ticket's, not checked against a vanilla source.
Known difference: push_reaction holds for a whole block, so all parts of infusion_altar and infernal_furnace are fixed; see the second follow_up.

## Resolution

### 2026-12-28T22:39:54Z · @conductor

61 blocks are IMMOVEABLE to pistons (arcane door, warded stones and glass, nitor and the other blocks with a tile entity in the original); the candles stay POPPED.
