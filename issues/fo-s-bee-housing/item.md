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

# forustry spec slice: bee_housing

## Description

Part mode on the slice bee_housing: files in target/fleet/parts/forestry_slices/bee_housing.txt, brief in target/fleet/prompts/forestry-slice.md

## Comments

### 2026-12-28T07:24:19Z · @spec-writer

[spec-writer] done: bee_housing part written: 6 blocks, 3 features, 14 tickets (about 1230k); BeekeepingLogic, apiary, bee house, apiarist's chest, candle, stump, swarm and naturalist chest outlined.
Files: planning/mods/forestry.parts/bee_housing.md, planning/mods/forestry.parts/bee_housing.features.json, planning/mods/forestry.tickets/bee_housing.json
blocks 6 (apiary, bee_house, apiarist_chest, beehive_swarm, candle, candle_stump), items 0, features 3 (apiary_logic, bee_house_logic, naturalist_chest), entities 0, multiblocks 0. Tickets 14, about 1230k effort: contract-a/-b (apiary, bee_house, apiarist_chest), contract-c/-d (beehive_swarm, candle, candle_stump), bee_housing-beekeeping-logic, bee_housing-beekeeping-death-flowers, apiary-content, apiary-gui, bee-house-content, bee-house-gui, naturalist-chest, apiarist-chest, candle, swarm. Keys of other slices: bee_genetics-breeding, bee_genetics-bee-produce, bee_genetics-bee-species (logic). Alveary uses bee_housing-beekeeping-logic. make fleet-tickets MOD=forustry CHECK=1 shows no line of this slice. Not run: make fleet-inbox (the slice brief forbids it). Unread: BeekeepingLogic ctor 56-60 (inferred), writeData/readData, TileBeeHousingBase.doPollenFX, BlockCandle texture and getDrops, TileCandle.toIntColour, EnumTankLevel thresholds, InventoryUtil.tryAddStack, TileApiaristChest.migrateFromLegacyBlock, IAccessHandler, BeekeepingMode wear, GUI icon textures and sizes, BlockBeehives swarm, the naturalist chest's inventory class.

### 2026-12-28T07:25:28Z · @spec-writer

[spec-writer] done: bee_housing part written (6 blocks, 3 features, 14 tickets, about 1230k). Re-checked the product claim: products that do not fit are lost (no queue, no error, work continues). Only pending offspring are queued in spawn (saved to NBT, not synced) and only they set NO_SPACE_INVENTORY and stop the hive.
Files: planning/mods/forestry.parts/bee_housing.md, planning/mods/forestry.parts/bee_housing.features.json, planning/mods/forestry.tickets/bee_housing.json
blocks 6, items 0, features 3, entities 0, multiblocks 0, tickets 14 (about 1230k). Depends on bee_genetics-breeding, bee_genetics-bee-produce, bee_genetics-bee-species; alveary uses bee_housing-beekeeping-logic. Evidence: BeekeepingLogic 56-62 (ctor), 103-119 (writeData/readData, no spawn), 133-134 (NO_SPACE from addPendingProducts), 210-220 (doProduction ignores return), 222-236, 148; InventoryBeeHousing.addProduct 58-60; InventoryUtil.tryAddStack 376-384; addStack 390-436 never reduces the stack. spawn uses: lines 48, 74, 90-98, 133, 148. Not run: make fleet-inbox (slice brief forbids it).

### 2026-12-28T07:25:28Z · @conductor

Report filed, status not changed to done: issuectl close fo-s-bee-housing: Error: validation: issue fo-s-bee-housing already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T07:24:19Z · @conductor

bee_housing part written: 6 blocks, 3 features, 14 tickets (about 1230k); BeekeepingLogic, apiary, bee house, apiarist's chest, candle, stump, swarm and naturalist chest outlined.
