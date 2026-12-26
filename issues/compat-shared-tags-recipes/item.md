---
created: 2026-12-25
updated: 2026-12-25
type: feature
status: open
priority: high
epic: rekkit-core-3
labels:
- core
- compat
- for:buildcraft
- for:industrialcraft_2
- for:redpower_2
---

# Cross-mod #c: tags, recipe unification, and Macerator/Alloy Furnace ore interop

## Description

Add missing c: tags in mods/buildcraft (gears, wrench, oil, fuel) and ensure all shared materials in industrialcraft_2 and redpower_2 carry canonical rekkit_core::materials::tags (ingots/tin, ingots/silver, ingots/bronze, rubber, empty_cells, tools/wrench, ores/*). Replace the 46 hardcoded IC2 recipes (tin_ingot, bronze_ingot, rubber, empty_cell, wrench) and 13 hardcoded RP2 recipes (tin_ingot, silver_ingot, rubber) with #c: tags. Wire IC2 Macerator to crush RP2 ores (ore_tin, ore_silver, ore_tungsten, ore_ruby, ore_sapphire, ore_nikolite) and RP2 Alloy Furnace to accept IC2 tin/copper/bronze/silver via rekkit_core::materials::classify.
