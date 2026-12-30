---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o2-chest-loot
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-enchantments', '@thaumcraft-3-enchantments-2', '@thaumcraft-3-resources-5', '@thaumcraft-3-resources-6', '@thaumcraft-3-thaumium-5']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Chest loot

Add the items to the vanilla chests: simple dungeon; jungle temple and desert pyramid; mineshaft, stronghold corridor and crossing; stronghold library; village weaponsmith. The original added weighted entries to each chest's own pool: choose the chance of an extra roll so an item is about as frequent as its weight beside that chest's vanilla entries, and write the sum in the ticket's report. If the engine has no loot modifier files, report it and do not replace vanilla tables. Done: the chest loot scenario passes. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~110k tokens.
Covers: chest_loot
Read first: spec Chest loot tables
Java: Config#initLoot
Files: mods/thaumrust_3/content/data/thaumrust_3/loot_table/inject/dungeon.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/inject/temple.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/inject/corridor.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/inject/stronghold_library.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/inject/blacksmith.json, mods/thaumrust_3/content/data/thaumrust_3/neoforge/loot_modifiers/chests.json

## Comments

### 2026-12-27T23:07:48Z · @conductor

If the engine does not read neoforge loot modifier files, the hook loot_table_load (horizon/crates/horizon-mod-vocab/src/hooks/loot_table_load.rs) is there; check it before reporting a gap.

### 2026-12-28T15:02:05Z · @content-author

[content-author] done: Chest loot added to the 8 vanilla chests with 5 add_table loot modifiers and 5 inject tables; no vanilla table replaced. No scenario has been played; contract scenarios 0-7 cannot pass as written (see follow_ups).
Files: mods/thaumrust_3/content/data/thaumrust_3/loot_table/inject/dungeon.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/inject/temple.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/inject/corridor.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/inject/stronghold_library.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/inject/blacksmith.json, mods/thaumrust_3/content/data/thaumrust_3/loot_modifiers/dungeon.json, mods/thaumrust_3/content/data/thaumrust_3/loot_modifiers/temple.json, mods/thaumrust_3/content/data/thaumrust_3/loot_modifiers/corridor.json, mods/thaumrust_3/content/data/thaumrust_3/loot_modifiers/stronghold_library.json, mods/thaumrust_3/content/data/thaumrust_3/loot_modifiers/blacksmith.json
STATUS: done. COUNTS: blocks 0, items 0, recipes 0, loot tables 5 (+5 loot modifiers), lang keys 0. CHECK: make check-mods MOD=thaumrust_3 pass; make content-gen NAME=chest_loot wrote nothing; make contract-check OWNER=content-author fails with 55 problems, none about chest_loot. MISSING: none.

PATH CHANGE: the ticket named neoforge/loot_modifiers/chests.json. The engine only reads data/<ns>/loot_modifiers/<path>.json, one table per file (horizon/docs/modding/src/how-to/items/global-loot-modifiers.md), so there are five files there and no chests.json.

THE SUM: each chest's pool rolls as often as the vanilla pool it stands beside, with an empty entry of weight V (the sum of that vanilla pool's weights in the prepared Minecraft 26.4.1 data) beside our entries of total weight S. Each roll gives an item of weight w with chance w/(V+S), as if it had been added to that pool; the vanilla rolls themselves are not diluted. Expected Thaumcraft stacks per chest = average rolls * S/(V+S):
- simple_dungeon (first pool, rolls 1-3): V 144, S 75: 2*75/219 = 0.68
- jungle_temple (2-6): V 89, S 18: 4*18/107 = 0.67
- desert_pyramid (first pool, 2-4): V 247, S 18: 3*18/265 = 0.20
- abandoned_mineshaft (second pool, 2-4): V 98, S 15: 3*15/113 = 0.40
- stronghold_corridor (2-3): V 101, S 15: 2.5*15/116 = 0.32
- stronghold_crossing (1-4): V 62, S 15: 2.5*15/77 = 0.49
- stronghold_library (2-10): V 52, S 35: 6*35/87 = 2.41
- village_weaponsmith (3-8): V 107, S 10: 5.5*10/117 = 0.47
Modern dungeon and mineshaft chests split their loot over several pools; the pool with the treasure (dungeon) and the one with ingots and food (mineshaft) were my choice. The temple and corridor tables hold one pool per chest, chosen by neoforge:loot_table_id, which keeps the root chest's id inside an added table (horizon-world/src/loot/query.rs).

## Resolution

### 2026-12-28T15:02:05Z · @conductor

Chest loot added to the 8 vanilla chests with 5 add_table loot modifiers and 5 inject tables; no vanilla table replaced. No scenario has been played; contract scenarios 0-7 cannot pass as written (see
