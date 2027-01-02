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

# forustry spec slice: bee_items

## Description

Part mode on the slice bee_items: files in target/fleet/parts/forestry_slices/bee_items.txt, brief in target/fleet/prompts/forestry-slice.md

## Comments

### 2026-12-28T07:32:05Z · @spec-writer

[spec-writer] done: bee_items slice written: 46 items, 7 wild hive blocks, 4 features; 57 tickets (~3120k tokens); swarm hive left to bee_housing.
Files: planning/mods/forestry.parts/bee_items.md, planning/mods/forestry.parts/bee_items.features.json, planning/mods/forestry.tickets/bee_items.json
Counts: blocks 7 (beehive_forest, meadows, desert, jungle, end, snow, swamp; beehive_swarm removed, bee_housing owns it), items 46 (4 gene items, scoop, beealyzer, habitat_locator, imprinter, 2 minecarts, 3 frames, 4 armour, 17 combs, 3 honey drops, 2 pollen, 4 propolis, honeydew, royal_jelly, wax_cast), features 4 (village_bee_house, village_trades, hive_worldgen, habitat_search), tickets 57 (36 test-smith contract tickets in 18 groups, 17 build tickets, 4 content-author tickets chained on gen_bee_items.py), effort 3120k. Keys of other slices depended on: bee_genetics (genome and species, for the gene items, the beealyzer and the habitat locator), bee_housing (swarm hive block and apiary/bee house, the minecart GUI through GuiBeeHousing), bee_effects (armour hazard causes). Ticket keys of those slices not named. Not read: HiveDrop/IHiveDrop (drop numbers from map_bees), ItemInventoryImprinter, GuiAlyzer pages 4, 6 and overview, EntityMinecartBeeHousingBase, ArmorMaterial.CLOTH values, Config.getBeehivesAmount default, villager helper func_74893_a name, the trade villager profession, scoop's other harvestable blocks, the flower search (lives in bee_housing BeekeepingLogic; hive placement has none). Textures and sprite assets are not in any ticket.

## Resolution

### 2026-12-28T07:32:05Z · @conductor

bee_items slice written: 46 items, 7 wild hive blocks, 4 features; 57 tickets (~3120k tokens); swarm hive left to bee_housing.
