---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o3-recipes-blocks-b
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-messages', '@thaumcraft-3-messages-2', '@thaumcraft-3-recipe']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Block recipes: infusion

17 of the 18 infusion recipes whose result is a block, one file each, with vis, aspects and research exactly as in the Java; the arcane bore is o3-recipes-bore. Unused symbols of a pattern (M of the bellows) are left out. A block content ticket that already wrote one keeps it. Done: every such recipe has a file, make check-mods is clean, the count is in the report. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~110k tokens.
Covers: block_recipes
Read first: spec Recipes of blocks
Java: Config:909-922, Config:968-1021, Config:1045-1060, Config:1093-1108, Config:1168-1251, Config:1264-1281, Config:1562-1581
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/blocks

## Comments

### 2026-12-28T05:35:29Z · @content-author

[content-author] done: 17 of the 18 infusion recipes that make a block are written, one file each; the arcane bore is left to o3-recipes-bore. make check-mods passes.
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/blocks/crystal_core.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/blocks/hungry_chest.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/blocks/arcane_levitator.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/blocks/arcane_ear.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/blocks/magic_mirror.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/blocks/arcane_door.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/blocks/arcane_pressure_plate.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/blocks/brain_in_a_jar.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/blocks/air_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/blocks/fire_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/blocks/water_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/blocks/earth_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/blocks/vis_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/blocks/mixed_crystal_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/blocks/crystal_capacitor.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/blocks/arcane_alembic.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/blocks/arcane_bellows.json
STATUS: done. COUNTS: blocks 0, items 0, recipes 17, loot tables 0, lang keys 0. CHECK: make check-mods MOD=thaumrust_3 pass; it does not run the mod's own recipe reader, so these files have not been loaded by RecipeBook::load, only written to the format in src/recipes/book.rs. make contract-check OWNER=content-author still fails with 218 problems, none about these recipes in what I read (blocks not in the port yet, and contract and model problems of other tickets). make content-gen NAME=block_recipes had nothing to write. MISSING: arcane_bore (o3-recipes-bore). File names match the ids in src/research/book.rs. order is the line in Config; the five single-shard clusters share 1203, their patterns do not overlap. The portable hole of the mirror takes any damage (-1 in the Java). The unused M of the bellows is left out. No scenario was played.

## Resolution

### 2026-12-28T05:35:29Z · @conductor

17 of the 18 infusion recipes that make a block are written, one file each; the arcane bore is left to o3-recipes-bore. make check-mods passes.
