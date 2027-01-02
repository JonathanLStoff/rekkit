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

# thaumrust_3: the bellows item pumps, and clusters give 2 experience

# thaumrust_3: the bellows item pumps, and clusters give 2 experience

1. **Arcane bellows item.** The renderer `thaumrust_3:arcane_bellows` (hooks/src/glue/blocks/render_devices.rs) draws the item with its bag pumping (TileBellowsRenderer:25-28) but is not used yet. Split `models/block/arcane_bellows.json`, with the same textures and coordinates, into the model files the renderer names (`models/item/arcane_bellows_still.json`, `..._plank.json`, and the bag; read their names and the expected coordinates in render_devices.rs) and point `items/arcane_bellows.json` at the renderer, the way `items/jar_of_essentia.json` does.
2. **Clusters.** Every smelting recipe of a native cluster gives 2 ingots (or 2 drops) and, in 1.4.7, 2 experience (one per item for a value of 1.0): set `experience` to 2.0 in the furnace recipes of the iron, gold, copper and cinnabar clusters where the original's value is 1.0 (`make java-find DIR=assets/decompiled/Thaumcraft TEXT=addSmelting`); check what the contracts of the clusters say.

Acceptance: `make check-mods MOD=thaumrust_3 COMPLETE=1` and `make agent-gate MOD=thaumrust_3` pass.

owns: mods/thaumrust_3/content/assets/thaumrust_3/models/item, mods/thaumrust_3/content/assets/thaumrust_3/items, mods/thaumrust_3/content/data/thaumrust_3/recipe

## Comments

### 2026-12-28T21:22:34Z · @content-author

[content-author] partial: Content is done: the bellows item uses its pumping renderer and all native cluster recipes give 2.0 experience. agent-gate fails on one Rust test, because src/recipes/bonus.rs:176 still says 1.0 (not this role's file).
Files: mods/thaumrust_3/content/assets/thaumrust_3/models/item/arcane_bellows_still.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/arcane_bellows_plank.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/arcane_bellows_bag.json, mods/thaumrust_3/content/assets/thaumrust_3/items/arcane_bellows.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/native_iron_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/native_gold_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_copper_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_lead_cluster_thermal_expansion.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_silver_cluster_rustpower_2.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_silver_cluster_thermal_expansion.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_tin_cluster_inrustrialcraft_2.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_tin_cluster_rustpower_2.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_tin_cluster_thermal_expansion.json
STATUS: content done, gate red. COUNTS: 0 blocks, 1 item definition, 3 item models, 9 recipes, 0 loot tables, 0 lang keys. CHECK: content-gen ok (0 written); make check-mods MOD=thaumrust_3 COMPLETE=1 pass; contract-check OWNER=content-author pass; make agent-gate MOD=thaumrust_3 FAIL: recipes::bonus::tests::coppers_file_is_the_same_recipe (1015 passed, 1 failed); the gate stopped there, so its later steps did not run. The bellows have not been looked at in game. The base of the item is thaumrust_3:block/arcane_bellows. Went beyond the ticket's list: tin, silver and lead clusters are also 2.0, because the original gives them the same 2 items at 1.0F (Config.java:2908, 2936, 3049; iron 612, gold 613, copper 2880). MISSING: a cinnabar cluster, named in the ticket: neither the original's addSmelting calls nor our items have one. Config.java:802 smelts cinnabar ORE into 1 quicksilver at 1.0F, so quicksilver_from_cinnabar_ore.json correctly stays at 1.0.

### 2026-12-28T21:23:50Z · @content-author

[content-author] blocked: Content is done and check-mods passes, but agent-gate still fails: src/recipes/bonus.rs:176 generates cluster recipes with experience 1.0 instead of 2.0, and that file is not this role's.
Files: mods/thaumrust_3/content/assets/thaumrust_3/models/item/arcane_bellows_still.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/arcane_bellows_plank.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/arcane_bellows_bag.json, mods/thaumrust_3/content/assets/thaumrust_3/items/arcane_bellows.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/native_iron_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/native_gold_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_copper_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_lead_cluster_thermal_expansion.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_silver_cluster_rustpower_2.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_silver_cluster_thermal_expansion.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_tin_cluster_inrustrialcraft_2.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_tin_cluster_rustpower_2.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_tin_cluster_thermal_expansion.json
STATUS: blocked. All listed files were written by the previous agent on this bead; this run changed no content by hand, only re-ran the checks. COUNTS: 0 blocks, 1 item definition, 3 item models, 9 recipes, 0 loot tables, 0 lang keys. CHECK: content-gen ran; make check-mods MOD=thaumrust_3 COMPLETE=1 pass; contract-check OWNER=content-author pass; make agent-gate MOD=thaumrust_3 FAIL (1015 passed, 1 failed: recipes::bonus::tests::coppers_file_is_the_same_recipe, bonus.rs:380, file 2.0 vs generated 1.0). Gate steps after the unit tests have not run. The bellows item has not been looked at in game. Tin, silver and lead clusters were also set to 2.0, beyond the ticket's list (earlier agent's finding: Config.java:2908, 2936, 3049). MISSING: no cinnabar cluster exists in the original or in our items (earlier agent's finding: Config.java:802 smelts cinnabar ore to 1 quicksilver at 1.0, so that recipe stays 1.0).

## Resolution

### 2026-12-28T21:27:28Z · @conductor

Content done; the generated recipe is in tc3-jar-weather; the look in game in step 8.
