---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-recipes-arcane
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-keys-3', '@thaumcraft-3-recipe', '@thaumcraft-3-resources-6', '@thaumcraft-3-robes-3']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Recipes: arcane

Enchanted fabric, 3 robes, thaumometer, 2 keys; type thaumrust_3:arcane. Only recipes whose result is an item of this part or a vanilla item: a block's come with the block. One file each in the listed folder; the read lines hold others too. Ore-dictionary names become c: tags, metas the port's ids. Research keys, vis and aspects exactly as in the Java. Done: every such recipe in these lines has a file, make check-mods is clean, and the count is in the report. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~80k tokens.
Read first: spec 6. Recipes
Java: Config:962-967, Config:1074-1076, Config:1109-1110
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane

## Comments

### 2026-12-28T06:18:46Z · @content-author

[content-author] done: All 7 arcane item recipes (enchanted fabric, 3 robes, thaumometer, 2 keys) written; make check-mods passes. contract-check still fails, on contract/archive problems and missing entries outside this ticket's files.
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/enchanted_fabric.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/thaumaturges_robe.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/thaumaturges_leggings.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/thaumaturges_boots.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/thaumometer.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/iron_arcane_key.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/gold_arcane_key.json
STATUS: done. COUNTS: blocks 0, items 0, recipes 7, loot tables 0, lang keys 0. CHECK: make check-mods MOD=thaumrust_3 pass; make content-gen 0 files wrote, 582 kept (second run; the first run's count was not seen, but the folders sampled have no file newer than it); make contract-check OWNER=content-author FAILS with 327 problems. For this ticket's 7 items the only problem listed is the icon sheet (ss_core.png / ss_world.png) not found in the archives of asset-map.json. MISSING: none. File names are those src/research/book.rs recipe_ids names; order is the Config line. Wool of any damage is #minecraft:wool, ItemShard 2 is water_shard, ItemNugget 0 is minecraft:iron_nugget (spec line 413). The Java gives both keys count 2. up.p and up.bq were read as gold ingot and gold nugget from how the recipes use them, not looked up in a mapping. No Rust test was run and no recipe was tried in game.

## Resolution

### 2026-12-28T06:18:46Z · @conductor

All 7 arcane item recipes (enchanted fabric, 3 robes, thaumometer, 2 keys) written; make check-mods passes. contract-check still fails, on contract/archive problems and missing entries outside this ti
