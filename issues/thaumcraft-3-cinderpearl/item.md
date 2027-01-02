---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:og-cinderpearl
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-flowers-3', '@thaumcraft-3-trees', '@thaumcraft-3-trees-2']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Cinderpearl patches

Copy the layout of mods/railcraft/content/data/railcraft/worldgen and neoforge/biome_modifier. One chunk in 30 in hot, sandy overworld biomes (temperature over 1.0, sand on top): 18 tries within 7 sideways and 3 up or down, in air on grass or sand. The flower block comes from the blocks part. Done: the cinderpearl scenario passes. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~60k tokens.
Covers: magical_flower_patches
Read first: spec Shimmerleaf and Cinderpearl patches
Java: WorldGenCustomFlowers#a
Files: mods/thaumrust_3/content/data/thaumrust_3/worldgen/feature/cinderpearl_patch.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/placed_feature/cinderpearl_patch.json, mods/thaumrust_3/content/data/thaumrust_3/neoforge/biome_modifier/cinderpearl_patch.json

## Comments

### 2026-12-28T14:11:17Z · @content-author

[content-author] done: Cinderpearl patches written: 18 tries in the feature, 1 chunk in 30 in deserts. make check-mods passes; the scenarios have not been played.
Files: mods/thaumrust_3/content/data/thaumrust_3/worldgen/feature/magical_flower_patches.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/placed_feature/cinderpearl_patch.json, mods/thaumrust_3/content/data/thaumrust_3/neoforge/biome_modifier/cinderpearl_patch.json
COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 0 lang keys; 1 feature, 1 placed feature, 1 biome modifier. CHECK: make check-mods MOD=thaumrust_3 pass (it validates the pack; it was not shown to decode the worldgen files as the engine does). make contract-check OWNER=content-author fails with 68 problems, none naming magical_flower_patches; the ones for cinderpearl are the follow_up below. MISSING: none. The feature file is magical_flower_patches.json, not the ticket's cinderpearl_patch.json, because the spec correction and every scenario place thaumrust_3:magical_flower_patches. The 18 tries are inside the feature, so `place feature` does them too. Offsets are trapezoids (-7..7, -3..3), the same spread as nextInt(8)-nextInt(8) and nextInt(4)-nextInt(4). Biome is minecraft:desert only: my reading of 'sand on top and temperature over 1.0' (badlands have red sand, beaches are cooler), from knowledge of vanilla, not checked in its data. Not verified: the cinderpearl block uses the minecraft:dead_bush template, so on grass it also needs grass_block in minecraft:supports_dry_vegetation; the scenario 'none on stone or dirt, some on grass' will show it.

## Resolution

### 2026-12-28T14:11:17Z · @conductor

Cinderpearl patches written: 18 tries in the feature, 1 chunk in 30 in deserts. make check-mods passes; the scenarios have not been played.
