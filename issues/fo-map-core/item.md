---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: downright-abject-wax
labels:
- mod:forestry
- step:1
closed: 2026-12-28
closed_by: conductor
---

# forestry map: core, circuits, fluids, factory, energy

## Description

Map mode for the named modules of Forestry, both versions (1.7.10-4.2.16.64 wins). Writes planning/mods/forestry.parts/map_NAME.md and map_NAME.features.json. NAME=core

## Comments

### 2026-12-28T07:05:41Z · @spec-writer

[spec-writer] partial: Core, circuits, fluids, factory and energy mapped into map_core.md (outline, recipes, hazards and hooks). map_core.features.json was not written: the token budget ran out before the write.
Files: planning/mods/forestry.parts/map_core.md, target/fleet/progress/fo-map-core.md
Counts. Blocks: NEW registry variants 28 (BlockRegistryCore 12: core 2, soil 3, ore 3, storage 4; BlockRegistryFactory 11: TESR 8, plain 3; BlockRegistryEnergy 5, of which 3 are registered in PluginEnergy.preInit: PEAT, BIOGAS, CLOCKWORK). Outlined in the md: 28 plus 10 fluid blocks; copper ore and copper block left out (vanilla). features.json: 0 of about 135 entries written. Items: ItemRegistryCore 40 fields (39 without copper ingot, which is vanilla) expanding to tubes 13, circuit boards 4, crafting material 7, fruits 7; ItemRegistryFluids 3 empties plus 38 generated containers (OIL and FUEL containers left out, they need another mod's fluid). Fluids: 17 enum constants, 11 in forestryFluids, 10 with a block; WATER and LAVA vanilla; FUEL, OIL, CREOSOTE, STEAM not created here. Recipes: every crafting, smelting, fabricator, squeezer, still, moistener, fermenter, carpenter, solder, engine and fuel entry is in the md under Core recipes; no separate count was taken. Unread: PluginCore.FuelHandler (line 304); process bodies of bottler, centrifuge, worktable and analyzer; TilePowered and TileMill base constructors (arguments unlabelled); Circuit subclass limits; every mode setting default (recipe.output.*, fermenter.*, squeezer.*, fuel.*); OLD machine and engine meta. Item names not verified in Java: field_151007_F, field_151079_bi, field_151122_aG, field_151113_aN, field_150377_bs (names from vanilla obfuscated fields). Electrical engine and bio generator: no registration found in PluginEnergy. Not assessed: rekkit_core concepts (no other queued mod read).

### 2026-12-28T07:10:46Z · @spec-writer

[spec-writer] done: Forestry core, circuits, fluids, factory and energy map: features.json written (34 blocks, 108 items, 35 features), obfuscated names replaced with vanilla ids, mode defaults table added with normal numbers on every mode reference.
Files: planning/mods/forestry.parts/map_core.features.json, planning/mods/forestry.parts/map_core.md
Counts: 34 blocks (10 fluid blocks; copper ore and copper block left out as vanilla; the IC2 engines and mail blocks excluded), 108 items (35 core singles, 13 electron tubes, 4 circuit boards, 7 crafting materials, 7 fruits, 3 empty containers, 38 generated fluid containers, vial_catalyst OLD only; copper ingot left out), 35 features (8 circuits incl. OLD fire_dampener_1, 2 layouts, 11 fluids, 11 machine processes, 3 engine processes). Ids are unique across the file: fluid features are liquid_<fluid>. Settled: the three deliverables. Mode defaults: 'easy' column is the GameMode constructor default because no EASY.cfg exists; normal and hard from NORMAL.cfg and HARD.cfg. Obfuscated names: all 12 field_ names in the md are replaced by csv-mapped vanilla ids (ender tube # is ender_pearl; the old md had ender_eye's field); func_77664_n maps to setFull3D in the csv, so the md now says 'method name not confirmed' for the soldering iron. Not found: lang name for LEGACY_HONEY fluid and vial_catalyst (features.json name 'not found'); layout engine.tin Java class (java 'not found'). Still unread: PluginCore.FuelHandler (line 304), process bodies of Bottler, Centrifuge, Worktable and Analyzer, TilePowered and TileMill base constructors, Circuit subclass limits, OLD machine/engine meta. Farm circuits (20 constants) and apiculture-gated items (honeydew, royal jelly, pollen, honey drop, propolis, stained glass) are not in this map.

## Resolution

### 2026-12-28T07:10:46Z · @conductor

Forestry core, circuits, fluids, factory and energy map: features.json written (34 blocks, 108 items, 35 features), obfuscated names replaced with vanilla ids, mode defaults table added with normal nu
