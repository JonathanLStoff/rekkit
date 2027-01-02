---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:og-ores-single
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-cinnabar-3', '@thaumcraft-3-config', '@thaumcraft-3-ores', '@thaumcraft-3-ores-2']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Cinnabar and amber ore generation

Copy the layout of mods/railcraft/content/data/railcraft/worldgen and neoforge/biome_modifier. Two features placing single blocks, 15 tries per chunk each: cinnabar at y 0-50, amber 5-29 below the surface height. Vanilla's ore feature of size 1 may place nothing, so check that single blocks appear. Overworld only. The ore blocks come from the blocks part. Keep the original heights as they are; do not stretch them to the deeper modern world. Done: both ore scenarios pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~90k tokens.
Covers: ore_veins, world_generation
Read first: spec Ore veins
Java: ThaumcraftWorldGenerator#generateSurface
Files: mods/thaumrust_3/content/data/thaumrust_3/worldgen/feature/ore_cinnabar.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/placed_feature/ore_cinnabar.json, mods/thaumrust_3/content/data/thaumrust_3/neoforge/biome_modifier/ore_cinnabar.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/feature/ore_amber.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/placed_feature/ore_amber.json, mods/thaumrust_3/content/data/thaumrust_3/neoforge/biome_modifier/ore_amber.json

## Comments

### 2026-12-28T07:47:34Z · @content-author

[content-author] done: Cinnabar and amber ore generation data written: 15 single-block tries a chunk each, at the original heights, in overworld biomes. Not yet played in game.
Files: mods/thaumrust_3/content/data/thaumrust_3/worldgen/feature/ore_cinnabar.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/placed_feature/ore_cinnabar.json, mods/thaumrust_3/content/data/thaumrust_3/neoforge/biome_modifier/ore_cinnabar.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/feature/ore_amber.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/placed_feature/ore_amber.json, mods/thaumrust_3/content/data/thaumrust_3/neoforge/biome_modifier/ore_amber.json
STATUS: done. COUNTS: blocks 0, items 0, recipes 0, loot tables 0, lang keys 0; 2 features, 2 placed features, 2 biome modifiers. CHECK: make check-mods MOD=thaumrust_3 pass. content-gen: nothing to write. contract-check OWNER=content-author still FAILS with 67 problems, none naming cinnabar, amber or world generation (missing blocks and items such as shimmerleaf, warded_glass, thaumium tools, infused stones). MISSING: none for this ticket. Design: minecraft:replace_single_block instead of minecraft:ore size 1 (which may place nothing); from Horizon's code it replaces exactly the origin block, and only if it is in #minecraft:stone_ore_replaceables. Amber: WORLD_SURFACE_WG height, then offset -16 plus uniform -13..11 = -5..-29 (minecraft:offset allows only -16..16 a step). That single blocks appear was read from the feature code and contract, not observed in a running world; no scenario was played.

## Resolution

### 2026-12-28T07:47:34Z · @conductor

Cinnabar and amber ore generation data written: 15 single-block tries a chunk each, at the original heights, in overworld biomes. Not yet played in game.
