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

# forestry spec slice: farm_block

## Description

Part mode on the slice farm_block: files in target/fleet/parts/forestry_slices/farm_block.txt, brief in target/fleet/prompts/forestry-slice.md

## Comments

### 2026-12-28T07:31:04Z · @spec-writer

[spec-writer] done: farm_block slice written: 6 blocks, 4 features, 1 multiblock (farm_multiblock), 10 tickets (770k). Structure rules, controller cycle, targets, hydration, fertilizer, gearbox energy, inventory and sides, hatch, valve, control, socket, GUI, textures and recipes specified from the Java.
Files: planning/mods/forestry.parts/farm_block.md, planning/mods/forestry.parts/farm_block.features.json, planning/mods/forestry.tickets/farm_block.json, target/fleet/inbox/fo-s-farm-block.json
Counts: blocks 6 (farm_basic, farm_band, farm_gearbox, farm_hatch, farm_valve, farm_control), items 0 (block items only, farm_band is not an item), features 4 (farm_block_textures, farm_housing, farm_control_system, farm_gui), multiblocks 1 (farm_multiblock, moved out of features), entities 0, tickets 10 (770k: 4 build tickets farm_block-shape, farm_block-controller, farm_block-content, farm_block-glue; 6 test-smith tickets in pairs for basic/band/gearbox, hatch/valve/control and multiblock). Keys of other slices depended on: engines-powered-base (glue ticket, RF). Dependent but not keyed: farm_logic-base and workbenches-circuit-boards must come after farm_block-controller (the trait IFarmLogic and the socket methods are defined there). Unread: RectangularMultiblockControllerBase (base shell validity and half-unloaded handling), EnergyManager (constructor argument order and consumeEnergyToDoWork arguments), TankManager, InventoryAdapter, FarmLogicArboreal body, FarmController.hasLiquid/removeLiquid bodies (read: resource tank only), lang text for the messages, RenderFarmBlock and RenderFarmItem, PluginFarming recipes (taken from map_trees.md, lines 202 and 246-287 not opened). make fleet-tickets CHECK=1 was not run: the brief forbids make fleet-tickets without SCHEMA=1 while the ticket text asks for CHECK=1; the conductor should run the merge check.

## Resolution

### 2026-12-28T07:31:04Z · @conductor

farm_block slice written: 6 blocks, 4 features, 1 multiblock (farm_multiblock), 10 tickets (770k). Structure rules, controller cycle, targets, hydration, fertilizer, gearbox energy, inventory and side
