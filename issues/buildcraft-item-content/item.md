---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part03-content-items
- mod:buildrust
- role:content-author
- step:3
- ticket
blocked_by: ['@buildcraft-engine-content']
closed: 2026-12-24
closed_by: conductor
---

# buildrust: Item content: wrench, templates, gears, chipsets

A data table in mods/buildrust/gen_items.py that writes, through mods/buildrust/gen_lib.py as gen_engines.py does, the block or item JSON, blockstates, models, loot tables, English names and planning/mods/buildrust.contract/<id>.json of: blueprint, diamond_chipset, diamond_gear, gold_gear, golden_chipset, iron_chipset, iron_gear, pulsating_chipset, redstone_chipset, stone_gear, template, wooden_gear, wrench. The art is already sliced in content/assets/buildrust/textures. Done: make contract-check reports only scenario problems for these ids.

Size: ~200k tokens.
Covers: blueprint, diamond_chipset, diamond_gear, gold_gear, golden_chipset, iron_chipset, iron_gear, pulsating_chipset, redstone_chipset, stone_gear, template, wooden_gear, wrench
Read first: spec 6.2 Items, 7.1 Basic Components, 7.3 Assembly Recipes (D20; energy from the Java `AssemblyRecipe`, units unconfirmed)
Files: mods/buildrust/gen_items.py

## Comments

### 2026-12-24T22:12:24Z · @content-author

[content-author] done: 33 items, wrench scenario, gate swap recipes, facade model; assembly recipes are in src/silicon/recipes.rs from the Java
Files: mods/buildrust/gen_items.py
COUNTS: blocks 0, items 33, recipes 9 (8 shaped, 1 shapeless), loot tables 0, lang keys 33 (plus itemGroup key).
CHECK: python mods/buildrust/gen_items.py ok; pack_mod --check-only ok; contract-check for my ids: no findings for wrench, gears, template, blueprint, chipsets, pipe_waterproof, wires, gates; pipe_facade flagged (see follow_ups).
Inferred mappings: sprites from Java setIconIndex/getIconFromDamage (gate meta 0-6 -> 38-44 series 0, 54-60 series 1; chipsets 96-100; template 80, blueprint 82); pipe_facade sprite 0 is the Item default (no c() call). Dye items: black = minecraft:black_dye (dye meta 0), lapis = minecraft:lapis_lazuli (dye meta 4), green = minecraft:green_dye (cactus green, given). Recipe ingredients: up.o iron_ingot, up.p gold_ingot, up.n diamond, up.D stick, amq.z cobblestone, up.bn (pulsating input) is ender_pearl, two chipsets a craft.
Max stacks: template and blueprint 1 (ItemBptBase sets 1); everything else 64 (Java sets none).
Facade has no recipe here: Java makes one assembly recipe per block (3 pipeStructureCobblestone + block -> 6 facades, 8000 MJ).

## Resolution

### 2026-12-24T22:12:24Z · @conductor

33 items, wrench scenario, gate swap recipes, facade model; assembly recipes are in src/silicon/recipes.rs from the Java
