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

# forestry spec slice: engines

## Description

Part mode on the slice engines: files in target/fleet/parts/forestry_slices/engines.txt, brief in target/fleet/prompts/forestry-slice.md

## Comments

### 2026-12-28T07:17:50Z · @spec-writer

[spec-writer] done: Engines slice (TilePowered, TileEngine, Peat, Biogas, Clockwork, Electric engine, Bio Generator, electric circuits) outlined in planning/mods/forestry.parts/engines.md, features and 14 tickets (6 test-smith contract tickets) written; EU/RF and IC2 side rules left as not read.
Files: planning/mods/forestry.parts/engines.md, planning/mods/forestry.parts/engines.features.json, planning/mods/forestry.tickets/engines.json
counts: 5 blocks (engine_electric, engine_peat, engine_biogas, engine_clockwork, engine_generator), 2 items (peat, bituminous_peat), 7 features (4 electric circuits, 3 process_engine_*), 0 entities, 0 multiblocks; 14 tickets, about 1,060k tokens estimated (6 test-smith contract tickets, 2 per id group). Depends on other slices: none (powered base key engines-powered-base is provided here for other slices). Gui size for engines is unread (GuiForestryTitled base). Unread: TileBase tick and redstone helper, TileEngine mayBurn (64-66), EnergyStorage clamp, BasicSink/BasicSource side rules, TankManager/FluidHelper, EnumTankLevel, Circuit base and setLimit, ChipsetManager lookup, ForestryAPI.activeMode fuel settings, TilePowered save/load, TileEngineElectric setSocket. Map check: layout_engine_tin (Electric Engine) was not found in the Java as a layout and is covered by engine_electric. soil_peat (trees slice) is not covered by this slice. Circuit boards (circuit_board_*) are generic machine circuits, not in this slice. Peat items are listed here as engine fuel; the Peat soil and Bog are the trees slice.

### 2026-12-28T07:18:25Z · @spec-writer

[spec-writer] done: Engines slice (TilePowered, TileEngine, EnergyManager, Peat, Biogas, Clockwork, Electric engine, Bio Generator, electric circuits, fuel items) outlined in planning/mods/forestry.parts/engines.md with features and 17 tickets (6 test-smith contract tickets in 3 groups of two). Tickets check clean for engines; all remaining CHECK lines are other slices' blocks.
Files: planning/mods/forestry.parts/engines.md, planning/mods/forestry.parts/engines.features.json, planning/mods/forestry.tickets/engines.json
counts: 5 blocks (engine_electric, engine_peat, engine_biogas, engine_clockwork, engine_generator), 2 items (peat, bituminous_peat), 7 features (4 electric circuits, 3 process_engine_*), 0 entities, 0 multiblocks; 17 tickets, about 1,020k tokens estimated. Powered base key: engines-powered-base (mods/forestry/src/machines/powered.rs, domain-builder). No dependency on other slices' keys. Gui size for engines is unread (GuiForestryTitled base). Unread: TileBase tick and redstone helper, TileEngine mayBurn (64-66), EnergyStorage clamp, BasicSink/BasicSource side rules, TankManager/FluidHelper, EnumTankLevel, Circuit base and setLimit, ChipsetManager lookup, ForestryAPI.activeMode fuel settings, TilePowered save/load, TileEngineElectric setSocket. Map check: layout_engine_tin (Electric Engine) was not found as a layout and is covered by engine_electric. soil_peat (trees slice) is not in this slice. Circuit boards (circuit_board_*) are generic machine circuits, not in this slice.

### 2026-12-28T07:18:25Z · @conductor

Report filed, status not changed to done: For more information, try '--help'.. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T07:17:50Z · @conductor

Engines slice (TilePowered, TileEngine, Peat, Biogas, Clockwork, Electric engine, Bio Generator, electric circuits) outlined in planning/mods/forestry.parts/engines.md, features and 14 tickets (6 test
