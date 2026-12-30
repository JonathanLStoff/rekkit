---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: advanced-machines-3-2
labels:
- key:machines-content
- mod:advanced_rustchines
- role:content-author
- step:3
- ticket
blocked_by: ['@advanced-machines-contracts', '@advanced-machines-contracts-2', '@advanced-machines-scaffold', '@advanced-machines-extract']
closed: 2026-12-29
closed_by: conductor
---

# advanced_rustchines: Blocks, item, models, recipes, loot, lang

Three horizontal machines with an active state, the dust, three shaped recipes, the smelting recipe, tags c:dusts and pickaxe-mineable. Loot: IC2's advanced_machine_block; the wrench gives the machine. Done: make contract-check is clean on faces, shape and items.

Size: ~90k tokens.
Covers: rotary_macerator, singularity_compressor, centrifuge_extractor, refined_iron_dust, recipes
Read first: spec 3. Machines / devices, 6. Complete registry, 7. Recipes
Java: mod_IC2AdvancedMachines#modsLoaded
Files: mods/advanced_rustchines/gen_all.py

## Comments

### 2026-12-29T23:00:58Z · @content-author

[content-author] done: Content data for the three machines and refined iron dust: models (idle and active), blockstates, block and item JSON, loot, 3 shaped recipes, 1 smelting, tags, lang, creative tab. Both checks clean.
Files: mods/advanced_rustchines/content/assets/advanced_rustchines/models/block/rotary_macerator.json, mods/advanced_rustchines/content/assets/advanced_rustchines/models/block/rotary_macerator_active.json, mods/advanced_rustchines/content/assets/advanced_rustchines/blockstates/rotary_macerator.json, mods/advanced_rustchines/content/assets/advanced_rustchines/items/rotary_macerator.json, mods/advanced_rustchines/content/data/advanced_rustchines/horizon/block/rotary_macerator.json, mods/advanced_rustchines/content/data/advanced_rustchines/loot_table/blocks/rotary_macerator.json, mods/advanced_rustchines/content/data/advanced_rustchines/recipe/rotary_macerator.json, mods/advanced_rustchines/content/assets/advanced_rustchines/models/block/singularity_compressor.json, mods/advanced_rustchines/content/assets/advanced_rustchines/models/block/singularity_compressor_active.json, mods/advanced_rustchines/content/assets/advanced_rustchines/blockstates/singularity_compressor.json, mods/advanced_rustchines/content/assets/advanced_rustchines/items/singularity_compressor.json, mods/advanced_rustchines/content/data/advanced_rustchines/horizon/block/singularity_compressor.json, mods/advanced_rustchines/content/data/advanced_rustchines/loot_table/blocks/singularity_compressor.json, mods/advanced_rustchines/content/data/advanced_rustchines/recipe/singularity_compressor.json, mods/advanced_rustchines/content/assets/advanced_rustchines/models/block/centrifuge_extractor.json, mods/advanced_rustchines/content/assets/advanced_rustchines/models/block/centrifuge_extractor_active.json, mods/advanced_rustchines/content/assets/advanced_rustchines/blockstates/centrifuge_extractor.json, mods/advanced_rustchines/content/assets/advanced_rustchines/items/centrifuge_extractor.json, mods/advanced_rustchines/content/data/advanced_rustchines/horizon/block/centrifuge_extractor.json, mods/advanced_rustchines/content/data/advanced_rustchines/loot_table/blocks/centrifuge_extractor.json, mods/advanced_rustchines/content/data/advanced_rustchines/recipe/centrifuge_extractor.json, mods/advanced_rustchines/content/assets/advanced_rustchines/models/item/refined_iron_dust.json, mods/advanced_rustchines/content/assets/advanced_rustchines/items/refined_iron_dust.json, mods/advanced_rustchines/content/assets/advanced_rustchines/lang/en_us.json, mods/advanced_rustchines/content/data/advanced_rustchines/horizon/creative_tab/advanced_machines.json, mods/advanced_rustchines/content/data/advanced_rustchines/horizon/item/refined_iron_dust.json, mods/advanced_rustchines/content/data/advanced_rustchines/recipe/refined_iron.json, mods/advanced_rustchines/content/data/c/tags/item/dusts.json, mods/advanced_rustchines/content/data/minecraft/tags/block/mineable/pickaxe.json
Recipes: rotary_macerator = 7 inrustrialcraft_2:refined_iron + inrustrialcraft_2:macerator + inrustrialcraft_2:advanced_machine_block (RRR/RMR/RAR); singularity_compressor = minecraft:obsidian, inrustrialcraft_2:compressor, same A; centrifuge_extractor = inrustrialcraft_2:electrolyzed_water_cell, inrustrialcraft_2:extractor, same A; refined_iron.json = smelting refined_iron_dust to 1 inrustrialcraft_2:refined_iron, 200 ticks, 0 xp.
Checks: check-mods OK (69 content files); contract-check with and without OWNER: 0 findings. Files only; no scenario played.
For advanced-machines-block (hooks): block state names facing (north/south/west/east) and active (true/false, default false); template minecraft:white_glazed_terracotta, so no block entity comes from the template. No block entity type id or menu id exists yet in content, hooks or the contracts; the hooks ticket chooses them.
Slots, GUI 176x166, player inventory at (8,84) and (8,142):
rotary_macerator: 0 input (56,17), 1 charge (56,53), 2-3 outputs (115,25) (115,46), 4-7 upgrades (152,6) (152,24) (152,42) (152,60), 8 supplement (75,17); arrow (75,34); texture gui/rotary_macerator.png.
singularity_compressor: 0 input (56,17), 1 charge (56,53), 2 output (115,35), 3-6 upgrades as above; arrow (79,34).
centrifuge_extractor: 0 input (56,17), 1 charge (56,53), 2-4 outputs (115,17) (115,35) (115,53), 5-8 upgrades as above; arrow (79,34).
Bolt at (56,36) from (176,0) 14x14 up, full 5031; arrow from (176,14) 24x16 right, full 4000.
The loot table gives inrustrialcraft_2:advanced_machine_block and only with a pickaxe (requires_tool). Hooks must drop the slot contents on every break, and on a wrench give the machine itself instead of the loot table.
gen_all.py from the brief was not made: outside this ticket's allowed paths and content-gen covers it; the script used is target/fleet/scratch/advanced-machines-blocks/gen.py.

## Resolution

### 2026-12-29T23:00:58Z · @conductor

Content data for the three machines and refined iron dust: models (idle and active), blockstates, block and item JSON, loot, 3 shaped recipes, 1 smelting, tags, lang, creative tab. Both checks clean.
