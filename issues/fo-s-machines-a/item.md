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

# forustry spec slice: machines_a

## Description

Part mode on the slice machines_a: files in target/fleet/parts/forestry_slices/machines_a.txt, brief in target/fleet/prompts/forestry-slice.md

## Comments

### 2026-12-28T07:18:04Z · @spec-writer

[spec-writer] done: machines_a slice (bottler, carpenter, centrifuge, thermionic fabricator) outlined: process, slots, sides, tanks, gauges, sockets, save, recipe-manager matching rules; 13 tickets written.
Files: planning/mods/forestry.parts/machines_a.md, planning/mods/forestry.parts/machines_a.features.json, planning/mods/forestry.tickets/machines_a.json
COUNTS: blocks 4 (bottler, carpenter, centrifuge, fabricator), items 0, features 4 (recipe_manager_carpenter, recipe_manager_centrifuge, recipe_manager_fabricator, fabricator_smelting), entities 0, multiblocks 0; tickets 13 (4 test-smith contract tickets: machines_a-contract-a/b cover bottler+carpenter+centrifuge, machines_a-contract-c/d cover fabricator; 1 content-author machines_a-content; 4 domain-builder logic and 4 hook-engineer glue tickets), total effort 1480k, each under 200k. DEPENDS ON OTHER SLICES: engines-powered-base (TilePowered: energy buffer, work cycle timing, no-power behaviour, error codes, updateOnInterval, base save; in after of every machine ticket); recipe rows from map_core ('Core recipes', 'Factory crafting', carpenter table, fabricator smelting table) need the map_core key that writes them (not known to me); a circuit slice key for chipsets in the centrifuge socket (not known); the fluid slice for the glass fluid and the fluid_glass block/bucket_glass item (owned by map_core/goods, keys unknown); rekkit_core ghost crafting grid (not in rekkit_core; see open questions). UNREAD: StandardTank and FilteredTank internals (INTERNAL tankMode meaning for the fabricator; can_accept semantics), TilePowered, ItemStackUtil.isCraftingEquivalent wildcard rules, RecipeUtil.matches position rules, InventoryUtil.removeSets flags, FluidHelper.getFilledContainer, the GUI title and GUI height of bottler and centrifuge (defaults), the carpenter ghost cell 9 purpose, TileFabricator.getResult and getRecipe were read; the facing and model of the four blocks (preInit). Make contract-check, fleet-tickets CHECK=1 and fleet-inbox were not run (the slice brief forbids fleet-tickets without SCHEMA=1).

### 2026-12-28T07:18:50Z · @spec-writer

[spec-writer] done: machines_a slice (bottler, carpenter, centrifuge, thermionic fabricator) outlined: process, slots, sides, tanks, gauges, sockets, save, recipe-manager matching rules; 13 tickets written.
Files: planning/mods/forestry.parts/machines_a.md, planning/mods/forestry.parts/machines_a.features.json, planning/mods/forestry.tickets/machines_a.json
COUNTS: blocks 4 (bottler, carpenter, centrifuge, fabricator), items 0, features 4 (recipe_manager_carpenter, recipe_manager_centrifuge, recipe_manager_fabricator, fabricator_smelting), entities 0, multiblocks 0; tickets 13 (4 test-smith contract tickets: machines_a-contract-a/b cover bottler+carpenter+centrifuge, machines_a-contract-c/d cover fabricator; 1 content-author machines_a-content; 4 domain-builder logic and 4 hook-engineer glue tickets), total effort 1480k, each under 200k. DEPENDS ON OTHER SLICES: engines-powered-base (TilePowered: energy buffer, work cycle timing, no-power behaviour, error codes, updateOnInterval, base save; in after of every machine ticket); recipe rows from map_core ('Core recipes', 'Factory crafting', carpenter table, fabricator smelting table) need the map_core key that writes them (not known to me); a circuit slice key for chipsets in the centrifuge socket (not known); the fluid slice for the glass fluid and the fluid_glass block/bucket_glass item (owned by map_core/goods, keys unknown); rekkit_core ghost crafting grid (not in rekkit_core; see open questions). UNREAD: StandardTank and FilteredTank internals (INTERNAL tankMode meaning for the fabricator; can_accept semantics), TilePowered, ItemStackUtil.isCraftingEquivalent wildcard rules, RecipeUtil.matches position rules, InventoryUtil.removeSets flags, FluidHelper.getFilledContainer, the GUI title and GUI height of bottler and centrifuge (defaults), the carpenter ghost cell 9 purpose, TileFabricator.getResult and getRecipe were read; the facing and model of the four blocks (preInit). Make contract-check, fleet-tickets CHECK=1 and fleet-inbox were not run (the slice brief forbids fleet-tickets without SCHEMA=1).

### 2026-12-28T07:18:50Z · @conductor

Report filed, status not changed to done: issuectl close fo-s-machines-a: Error: validation: issue fo-s-machines-a already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T07:18:05Z · @conductor

machines_a slice (bottler, carpenter, centrifuge, thermionic fabricator) outlined: process, slots, sides, tanks, gauges, sockets, save, recipe-manager matching rules; 13 tickets written.
