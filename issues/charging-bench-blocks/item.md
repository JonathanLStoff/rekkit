---
created: 2026-12-30
updated: 2026-12-30
type: task
status: done
priority: normal
epic: charging-bench-3-2
labels:
- key:bench-content
- mod:charging_rustbench
- role:content-author
- step:3
- ticket
blocked_by: ['@charging-bench-contracts', '@charging-bench-contracts-2', '@charging-bench-skeleton', '@charging-bench-new']
closed: 2026-12-30
closed_by: conductor
---

# charging_rustbench: Blocks, models, recipes, drops, names

Three blocks that face the player four ways, their items, models, loot tables, axe tag, creative tab, language file and the three shaped recipes. Done: contract-check clean but for what hooks do.

Size: ~60k tokens.
Covers: charging_bench_mk1, charging_bench_mk2, charging_bench_mk3, recipes
Read first: spec 3. Machines / devices, 6. Complete registry, 7. Recipes
Files: mods/charging_rustbench/gen_all.py

## Comments

### 2026-12-30T08:42:08Z · @content-author

[content-author] done: Content of the three benches written: blocks, models, blockstates, items, loot, recipes, axe tag, menu type, creative tab, lang. contract-check OWNER=content-author: 0 problems. check-mods: OK (41 content files). Whole contract-check: 18 texture findings, all asset-smith's: the new faces are not in planning/replaced-assets.json. Not seen in game.
Files: mods/charging_rustbench/content/assets/charging_rustbench/models/block/charging_bench_mk1.json, mods/charging_rustbench/content/assets/charging_rustbench/blockstates/charging_bench_mk1.json, mods/charging_rustbench/content/assets/charging_rustbench/items/charging_bench_mk1.json, mods/charging_rustbench/content/data/charging_rustbench/loot_table/blocks/charging_bench_mk1.json, mods/charging_rustbench/content/data/charging_rustbench/horizon/block/charging_bench_mk1.json, mods/charging_rustbench/content/data/charging_rustbench/recipe/charging_bench_mk1.json, mods/charging_rustbench/content/assets/charging_rustbench/models/block/charging_bench_mk2.json, mods/charging_rustbench/content/assets/charging_rustbench/blockstates/charging_bench_mk2.json, mods/charging_rustbench/content/assets/charging_rustbench/items/charging_bench_mk2.json, mods/charging_rustbench/content/data/charging_rustbench/loot_table/blocks/charging_bench_mk2.json, mods/charging_rustbench/content/data/charging_rustbench/horizon/block/charging_bench_mk2.json, mods/charging_rustbench/content/data/charging_rustbench/recipe/charging_bench_mk2.json, mods/charging_rustbench/content/assets/charging_rustbench/models/block/charging_bench_mk3.json, mods/charging_rustbench/content/assets/charging_rustbench/blockstates/charging_bench_mk3.json, mods/charging_rustbench/content/assets/charging_rustbench/items/charging_bench_mk3.json, mods/charging_rustbench/content/data/charging_rustbench/loot_table/blocks/charging_bench_mk3.json, mods/charging_rustbench/content/data/charging_rustbench/horizon/block/charging_bench_mk3.json, mods/charging_rustbench/content/data/charging_rustbench/recipe/charging_bench_mk3.json, mods/charging_rustbench/content/assets/charging_rustbench/lang/en_us.json, mods/charging_rustbench/content/data/charging_rustbench/horizon/creative_tab/charging_bench.json, mods/charging_rustbench/content/data/charging_rustbench/horizon/menu/charging_bench.json, mods/charging_rustbench/content/data/minecraft/tags/block/mineable/axe.json
RECIPES (shaped, 1 each, P=#minecraft:planks): Mk1 UUU/P P/PPP U=inrustrialcraft_2:uninsulated_copper_cable; Mk2 UUU/PCP/PPP U=inrustrialcraft_2:gold_cable C=inrustrialcraft_2:electronic_circuit; Mk3 same with U=inrustrialcraft_2:hv_cable C=inrustrialcraft_2:advanced_circuit. All five ids have an item file and a recipe in mods/inrustrialcraft_2.
DECISIONS: (1) template minecraft:white_glazed_terracotta, the repo's usual four-way machine template: facing comes from the template, front to the placer. (2) hardness 1, resistance 1, stone sound, requires_tool false, axe tag, from the outline; map_color 13 (wood) and instrument BASS because it is a wood block. (3) push_reaction IMMOVEABLE so a piston can never lose or copy the contents. (4) ignited_by_lava left unset. (5) loot always drops the bench, with survives_explosion as advanced_rustchines has. (6) one menu type for the three. (7) no gen_all.py: make content-gen wrote the contract files; the small generator for the rest is target/fleet/scratch/charging-bench-blocks/gen.py.
FOR HOOKS (charging-bench-benches): blocks and items charging_rustbench:charging_bench_mk1, _mk2, _mk3. Only state property: facing = north|south|east|west, no active. Menu type charging_rustbench:charging_bench, 17 slots (0-11 work, 12 source, 13-16 upgrades), 3 data slots (i32), intended as 0 energy, 1 capacity, 2 base input limit (32/128/512); change data_slots if the hooks need another count. The block files name no menu: open it natively with block_container. Screen sheet charging_rustbench:textures/gui/charging_bench.png. Creative tab charging_rustbench:charging_bench. The loot table drops only the bench: hooks spill the 17 slots, and must not drop a second bench on the wrench path.

## Resolution

### 2026-12-30T08:42:08Z · @conductor

Content of the three benches written: blocks, models, blockstates, items, loot, recipes, axe tag, menu type, creative tab, lang. contract-check OWNER=content-author: 0 problems. check-mods: OK (41 con
