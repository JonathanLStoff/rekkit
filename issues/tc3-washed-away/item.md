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
blocked_by: ['@tc3-tower-desert']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: water and pistons against candles, nitor and plants

# thaumrust_3: water and pistons against candles, nitor and plants

1. **Water.** In 1.4.7 water washes away blocks of the "circuits" and "plants" materials. The engine does so only for blocks in `#minecraft:washed_away_by_fluids`: add `content/data/minecraft/tags/block/washed_away_by_fluids.json` with the 16 tallow candles, nitor, the flowers and saplings, and each other block of the mod whose Java material water could wash away (markers, crystal clusters, ... : look up each block's material in its constructor; a block of rock, glass, wood or iron is not washed away).
2. **Pistons** break a candle instead of pushing it: `"push_reaction": "POPPED"` (as the engine names it) in the 16 candle files, and in each other block of the mod with such a material that lacks it.

Acceptance: `make check-mods MOD=thaumrust_3 COMPLETE=1` and `make agent-gate MOD=thaumrust_3` pass; the report lists every block with its Java material and what it got, and writes out one contract scenario each for water and a piston against a candle as follow_ups, plain JSON in `why`, beginning with {"name":.

owns: mods/thaumrust_3/content/data

## Comments

### 2026-12-28T22:36:10Z · @content-author

[content-author] done: 21 blocks washed away by water (16 candles, nitor, 4 plants); 16 candles and nitor break under a piston; checks and gate pass, not tried live
Files: mods/thaumrust_3/content/data/minecraft/tags/block/washed_away_by_fluids.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/orange_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/magenta_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/light_blue_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/yellow_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/lime_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/pink_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/gray_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/light_gray_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/cyan_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/purple_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/blue_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/brown_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/green_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/red_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/black_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/nitor.json
Java material (constructor's agi field; names from the 1.4.7 Material field order, no vanilla source here to confirm) -> what the block got:
- 16 *tallow_candle: q circuits (BlockCandle:13) -> water tag, POPPED
- nitor: q circuits (BlockNitor:12) -> water tag, POPPED
- greatwood_sapling, silverwood_sapling, shimmerleaf, cinderpearl: k plants (BlockCustomPlant:17) -> water tag; push reaction left to the oak_sapling/dead_bush template (expected POPPED as in vanilla, not observed)
- greatwood_leaves, silverwood_leaves: j leaves (BlockMagicalLeaves:18), blocks movement -> no tag; push reaction left to the oak_leaves template (same)
- d wood -> nothing: 16 *_marker (BlockMarker:12), table, research_table, arcane_worktable (BlockTable:13), hungry_chest (BlockChestHungry:14), arcane_wood_block (BlockWooden:12), arcane_bellows, arcane_ear, arcane_pressure_plate, arcane_bore_base, arcane_bore (BlockWoodenDevice:19), arcane_levitator (BlockLifter:14), greatwood_log, silverwood_log (BlockMagicalLog:13)
- r glass -> nothing: 6 *_crystal_cluster, crystal_core, crystal_capacitor (BlockCrystal:20), magic_mirror (BlockMirror:14), warded_jar, brain_in_a_jar (BlockJar:12)
- f iron -> nothing: arcane_door (BlockArcaneDoor:13), crucible, arcane_alembic (BlockCrucible:20)
- e rock -> nothing: infernal_furnace (BlockArcaneFurnace:14), empty_space (BlockHole:12), arcane_stone_block, infusion_altar (BlockInfusionWorkbench:13), 16 *_warded_stone (BlockWarded:13), amber_block, amber_bricks, warded_glass (BlockCosmeticOpaque:15), obsidian_totem, obsidian_tile (BlockCosmeticSolid:11), cinnabar_ore, 6 *_infused_stone, amber_bearing_stone (BlockCustomOre:19)
- flux_goo: z clay (BlockFluxGoo:16) -> nothing
The ticket guessed markers and crystal clusters might wash away: they are wood and glass, so they do not.
COUNTS: 17 block files changed, 1 tag added (21 blocks); no items, recipes, loot tables or lang keys.
CHECK: make check-mods MOD=thaumrust_3 pass, COMPLETE=1 pass, contract-check OWNER=content-author pass, agent-gate pass (first run failed on another agent's cargo fmt in hooks/src/glue/blocks/warding.rs, second passed).
Not run live: neither water nor a piston was tried in the game; the two scenarios are unrun drafts.
MISSING: none.

## Resolution

### 2026-12-28T22:36:11Z · @conductor

21 blocks washed away by water (16 candles, nitor, 4 plants); 16 candles and nitor break under a piston; checks and gate pass, not tried live
