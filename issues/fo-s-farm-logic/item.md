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

# forustry spec slice: farm_logic

## Description

Part mode on the slice farm_logic: files in target/fleet/parts/forestry_slices/farm_logic.txt, brief in target/fleet/prompts/forestry-slice.md

## Comments

### 2026-12-28T07:32:49Z · @spec-writer

[spec-writer] done: farm_logic part: 18 features (base, soil/water, crop types, farmables, 13 logics), 10 tickets (about 1000k) covering all farm logics; tube-to-logic bindings listed in the spec; fleet-tickets CHECK reports no problems for farm_logic.
Files: planning/mods/forestry.parts/farm_logic.md, planning/mods/forestry.parts/farm_logic.features.json, planning/mods/forestry.tickets/farm_logic.json
Counts: blocks 0, items 0, features 18, tickets 10 (farm_logic-base, -crops, -arboreal, -orchard, -cocoa, -rubber, -peat, -reeds-succulent, -gourd, -infernal), effort 1000k. No contract tickets: logics are features, not blocks/items/entities/multiblocks. Keys depended on in other parts: farm_block-controller (trait; every ticket is after it; farm_block.json exists), the Forustry soil blocks (soil_humus, soil_bog_earth, soil_peat; peat ticket needs their key), industrialcraft_2 rubber wood and resin key (rubber ticket). Read: farming/logic all 39 classes except the IC2/GrowthCraft/AgriCraft/MFR compat farmables (out) and the orchard IC2 crop; FarmHelper; CircuitFarmLogic; PluginFarming preInit/doInit/registerRecipes; PluginIC2 doInit, preInit (grep only), registerRecipes (grep only); PluginExtraUtilities doInit (grep only). Unread: PluginExtraUtilities registerRecipes (the ender tube), farm inventory and FarmDirection, IFruitBearer, processIMCMessage members beyond the grep. Dropped map id farm_logic_poale (java FarmLogicPoale does not exist; it is FarmLogicReeds, already farm_logic_reeds). Ender left out of tickets: needs ExtraUtilities (not in planning/mod-names.json) and no tube is bound in this build. The features file adds no shared_with key on farm_logic_rubber; the IC2 ownership is in its attributes. Tube bindings are in the spec under 'farm_logic: tube bindings' and are for the controller/circuits slices to bind.

## Resolution

### 2026-12-28T07:32:49Z · @conductor

farm_logic part: 18 features (base, soil/water, crop types, farmables, 13 logics), 10 tickets (about 1000k) covering all farm logics; tube-to-logic bindings listed in the spec; fleet-tickets CHECK rep
