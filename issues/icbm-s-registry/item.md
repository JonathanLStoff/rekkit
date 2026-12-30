---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: achingly-humdrum-wall
labels:
- mod:icbm
- step:1
closed: 2026-12-28
closed_by: conductor
---

# rustbm spec slice: registry

Part mode on the slice registry: files in target/fleet/parts/icbm_slices/registry.txt, brief in target/fleet/prompts/icbm-slice.md

## Comments

### 2026-12-28T08:03:57Z · @spec-writer

[spec-writer] done: RustBM registry slice: 46 blocks, 61 items, 9 entities, 89 recipes, config, ore gen, tab, sounds, commands, IC2 bridge written; vanilla names from names.tsv.
Files: planning/mods/icbm.parts/registry.md, planning/mods/icbm.parts/registry.features.json, planning/mods/icbm.tickets/registry.json
Counts: 46 blocks, 61 items, 9 entities, 8 features, 89 recipes (ids rcp-*), 40 tickets kept, 1990k tokens. 44 of the 84 contract tickets were dropped because their ids (spikes, glass, camouflage, proximity_detector, signal_disrupter, flammable/poison spikes, minecarts, grenades, blast, explosive, explosive_minecart, grenade) are also in carriers and contraption contract tickets; those slices own the contracts. Keys of other slices depended on: carriers-contract-a-items-*, contraption-contract-*. Unread: TickHandler, ZhaPin kinds, DaoDan list, GUI classes, BlockMachine, sentry command classes, main RustBM preInit order, RecipeHelper, OreGenBase, UE library (IC2_RATIO, TO_IC2_RATIO not found in these classes). s_mine not in registry classes. bJia (BlockMulti 3886) has no brief id. Item ids 3911 duplicated (rocket_launcher and minecart).

## Resolution

### 2026-12-28T08:03:58Z · @conductor

RustBM registry slice: 46 blocks, 61 items, 9 entities, 89 recipes, config, ore gen, tab, sounds, commands, IC2 bridge written; vanilla names from names.tsv.
