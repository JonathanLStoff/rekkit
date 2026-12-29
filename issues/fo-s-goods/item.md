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

# forestry spec slice: goods

## Description

Part mode on the slice goods: files in target/fleet/parts/forestry_slices/goods.txt, brief in target/fleet/prompts/forestry-slice.md

## Comments

### 2026-12-28T07:40:37Z · @spec-writer

[spec-writer] done: Goods slice (backpacks, crates, food) outlined: 12 spec systems, 101 items, 3 features, 30 tickets (about 1840k).
Files: planning/mods/forestry.parts/goods.md, planning/mods/forestry.parts/goods.features.json, planning/mods/forestry.tickets/goods.json
Counts: blocks 0, items 101 (14 backpacks, crate, 79 crated items, 7 food and infuser), features 3 (backpack_pickup, backpack_resupply, infuser_beverages), entities 0, multiblocks 0, tickets 30 (16 test-smith contract tickets in two sets, 2 crate generator contract tickets, 12 build tickets; contract tickets use forestry.contract and forestry.contract_b). Keys of other slices: naturalist backpack accept depends on the bee and butterfly species roots (isMember), and the builder list on the apiary candle and stump blocks; the bees and butterflies slices must supply those keys. Not run: make fleet-tickets CHECK=1 (the slice brief forbids it without SCHEMA=1; run it from the conductor). Not run: make fleet-inbox (slice brief). Compat crates (IC2 6, Natura 36) are out of scope. Unread: ItemRegistryStorage stack size (backpack max stack not found), the adventurer config list, InfuserMixture.matches, BackpackDefinition.getName, InventoryUtil.moveItemStack, getInventoryHit, ItemInventory persistence, GuiForestry default size, ItemBackpack func_77623_v name. Generators gen_goods.py, gen_crates.py, gen_contracts_crates.py and gen_contracts_crates_b.py do not exist yet (mods/forestry absent); tickets name them. Bug fixed in the port: ItemBeverage.onFoodEaten overwrites the held slot with the bottle when two or more meads are held (loss and duplicate).

## Resolution

### 2026-12-28T07:40:37Z · @conductor

Goods slice (backpacks, crates, food) outlined: 12 spec systems, 101 items, 3 features, 30 tickets (about 1840k).
