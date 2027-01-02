---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:content-author
- ticket
closed: 2026-12-28
closed_by: conductor
---

# Block sounds: name a block, not a material (the game refuses the mod)

The game refused the whole mod on its first run: "thaumrust_3:arcane_alembic: sounds minecraft:metal is not a block".
`sounds` in `mods/thaumrust_3/content/**/horizon/block/<name>.json` names a vanilla BLOCK whose sounds are used, not a material.

Replace in every block file (46 blocks): `minecraft:metal` (arcane_alembic, crucible) with `minecraft:iron_block`;
`minecraft:wood` (27 blocks: arcane_bellows, arcane_bore, arcane_ear, the markers, tables ...) with `minecraft:oak_planks`;
`minecraft:wool` (the 16 tallow candles and nitor) with `minecraft:white_wool`.
If the block's contract names another sound of the original, follow the contract. Do it with one small script, not file by file,
then check with a second one that no block file of the mod names a `sounds` value other than a real block
(glass, stone, iron_block, oak_planks, white_wool, grass_block, slime_block, oak_log are fine).
If the contracts (`planning/mods/thaumrust_3.contract/`) hold the same wrong value, say so in your report as a follow-up; do not edit them.
Finish with `make check-mods MOD=thaumrust_3`.

## Comments

### 2026-12-28T14:53:09Z · @content-author

[content-author] done: 46 block files now name a real block in `sounds` (2 iron_block, 27 oak_planks, 17 white_wool); no other value is wrong; check-mods passes. The game was not re-run.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_alembic.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_bellows.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_bore.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_bore_base.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_ear.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_levitator.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_pressure_plate.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_wood_block.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_worktable.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/black_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/black_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/blue_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/blue_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/brown_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/brown_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/crucible.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/cyan_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/cyan_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/gray_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/gray_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/green_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/green_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/hungry_chest.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/light_blue_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/light_blue_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/light_gray_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/light_gray_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/lime_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/lime_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/magenta_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/magenta_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/nitor.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/orange_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/orange_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/pink_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/pink_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/purple_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/purple_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/red_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/red_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/research_table.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/table.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/white_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/yellow_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/yellow_tallow_candle.json
STATUS: done. COUNTS: 46 blocks changed; 0 items, recipes, loot tables, lang keys. CHECK: make check-mods MOD=thaumrust_3 pass. A second script listed every `sounds` value in the mod's block files: only glass, grass_block, iron_block, oak_log, oak_planks, slime_block, stone, white_wool. The contracts hold no block sound value (no metal/wood/wool, and no other sound for these blocks), so there was nothing to follow or correct there. make content-gen wrote no files. make contract-check OWNER=content-author FAILS with 55 problems, none about sounds and none touched here: outside this ticket, listed as follow-ups. MISSING: 16 <colour>_warded_stone blocks, portable_hole, wand_of_equal_trade, wand_of_excavation (not in this ticket).

## Resolution

### 2026-12-28T14:53:09Z · @conductor

46 block files now name a real block in `sounds` (2 iron_block, 27 oak_planks, 17 white_wool); no other value is wrong; check-mods passes. The game was not re-run.
