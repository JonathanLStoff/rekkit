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

# thaumrust_3: loose ends of the content, fourth round

Small JSON edits under mods/thaumrust_3/content. Some may be done: check first. Do these:
- warded stones must not require a tool (requires_tool false in their 16 block JSON files) (thaumcraft-3-warded-26)
- burial mound and hilltop stones chests miss the Thaumcraft dungeon loot (thaumcraft-3-burial-4)
- tin_nugget, silver_nugget and lead_nugget have no item JSON (thaumcraft-3-tin-7)
- content file horizon/menu/arcane_bore.json is still missing (thaumcraft-3-content-6)
- essentia_phial and wisp_essence are in no creative tab (thaumcraft-3-essentia-8)
- recipes for the thaumium armour, Goggles of Revealing and Boots of the Traveller (thaumcraft-3-recipes-10)
- the thaumium tools have no crafting recipes (thaumcraft-3-thaumium-8)
- smelting recipes for the native tin, silver and lead clusters (thaumcraft-3-smelting-2)
Detail of each: issues/<name>/item.md. Some may be done already: check first.
Done: each line is true; `make check-mods MOD=thaumrust_3` passes.

## Comments

### 2026-12-28T17:01:11Z · @content-author

[content-author] done: Four lines fixed (warded stones, chest loot, bore menu, cluster smelting), three were already done; the three nugget item files were deliberately not written because other mods own those items. check-mods passes; contract-check still fails with 37 problems, none in files of this ticket.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/block/black_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/blue_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/brown_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/cyan_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/gray_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/green_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/light_blue_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/light_gray_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/lime_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/magenta_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/orange_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/pink_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/purple_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/red_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/white_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/yellow_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/arcane_bore.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/chests/burial_mound.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/chests/hilltop_stones.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_tin_cluster_rustpower_2.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_tin_cluster_thermal_expansion.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_tin_cluster_inrustrialcraft_2.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_silver_cluster_rustpower_2.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_silver_cluster_thermal_expansion.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_lead_cluster_thermal_expansion.json
COUNTS: 16 blocks edited, 0 items, 6 recipes added, 2 loot tables edited, 1 menu added, 0 lang keys. CHECK: make check-mods MOD=thaumrust_3 pass; make contract-check OWNER=content-author FAILS with 37 problems (models, one multiblock contract, one sounds scenario), see follow_ups. Nothing was tried in the game.
Per line: (1) warded stones: all 16 had requires_tool true, now false (BlockWarded:33-35). (2) Chests: the Java fills them from dungeonChest, once in the mound (WorldGenMound:2503,2519) and twice at the hilltop (WorldGenHilltopStones:79-85); each table got a pool nesting thaumrust_3:inject/dungeon with rolls 1 and 2. (3) Nuggets: NOT written on purpose. The spec ('Left to vanilla or not registered') gives tin and silver to rustpower_2 and lead to thermal_expansion, the contracts expect those ids and no thaumrust_3 one, and the crucible recipes and smelting bonuses already give #c:nuggets/<metal>. (4) menu/arcane_bore.json: slots 2, as src/arcane_bore.rs:17 SLOTS. (5) essentia_phial and wisp_essence: already in the creative tab. (6) Thaumium armour (recipe/crafting), goggles (recipe/infusion/misc) and boots (recipe/infusion/gear): already there. (7) five thaumium tools: already in recipe/crafting. For 5-7 only presence was checked, not the patterns against the Java. (8) Clusters: 2 ingots, 1.0 xp (Config:2908, 2936; lead by the contract and the ticket, its Java line not read). A smelting result needs an item id, so there is one file per supplying mod behind neoforge:mod_loaded, and only one is on at a time. My choice of order: rustpower_2, thermal_expansion, inrustrialcraft_2 (tin); rustpower_2, thermal_expansion (silver); thermal_expansion (lead). The Java takes the first registered ingot.
MISSING: tin_nugget, silver_nugget, lead_nugget item JSON (owned by other mods).

## Resolution

### 2026-12-28T17:01:11Z · @conductor

Four lines fixed (warded stones, chest loot, bore menu, cluster smelting), three were already done; the three nugget item files were deliberately not written because other mods own those items. check-
