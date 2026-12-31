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

# forustry spec slice: core_blocks

## Description

Part mode on the slice core_blocks: files in target/fleet/parts/forestry_slices/core_blocks.txt, brief in target/fleet/prompts/forestry-slice.md

## Comments

### 2026-12-28T07:45:16Z · @spec-writer

[spec-writer] done: core_blocks spec part written: 18 blocks, 42 items, 14 features, 33 tickets (~1910k); CHECK clean for this slice.
Files: planning/mods/forestry.parts/core_blocks.md, planning/mods/forestry.parts/core_blocks.features.json, planning/mods/forestry.tickets/core_blocks.json
Counts: 18 blocks (soil x3, ore x2, storage x3, 10 fluid blocks; legacy honey has no block), 42 items (apatite, 41 containers incl. 3 empties; water and lava capsules are 1.4.7 only), 14 features (11 liquids, machine_base, gen_apatite, gen_tin), 0 entities, 0 multiblocks; tickets: 33 (~1910k) in planning/mods/forestry.tickets/core_blocks.json, CHECK=1 clean for core_blocks lines. Keys this slice depends on or shares: core_items owns the peat and pipette items (its contract tickets write peat.json and pipette.json; core_blocks drops peat from soil only); workbenches owns analyzer and escritoire contracts (not built here). Other machine slices should `after` core_blocks-machine-base. Unread: FluidHelper, TankManager, FakeTankManager, AccessHandler, WorldGenBase, BlockType*, BlockCore, BlockStructure, IMachineProperties*, the analyzer/escritoire tiles, Config defaults (Config.isFluidEnabled, isBlockEnabled, generateTinOre). Layout: no decided home for block rules, so tickets use mods/forestry/src/core_blocks/*.rs and mods/forestry/hooks/src/glue/core_blocks.rs (conductor to confirm). Water and lava containers (can_water, can_lava, wax_capsule_water, refractory_water, refractory_lava) are kept with a 1.4.7 tag; confirm whether to port. Brief said not to run fleet-tickets without SCHEMA=1, but the bead's brief and the spec-writer role require CHECK=1; ran CHECK=1.

## Resolution

### 2026-12-28T07:45:16Z · @conductor

core_blocks spec part written: 18 blocks, 42 items, 14 features, 33 tickets (~1910k); CHECK clean for this slice.
