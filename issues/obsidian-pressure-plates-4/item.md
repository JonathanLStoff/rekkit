---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: obsidian-pressure-plates
labels:
- mod:oxidized_pressure_plates
- step:1
- story
closed: 2026-12-28
closed_by: conductor
---

# oxidized_pressure_plates: 1 Spec

## Description

## Comments

### 2026-12-28T14:51:29Z · @spec-writer

[spec-writer] done: Map pass: spec and outline of all 8 plates (2 kinds x plain, silent, shrouded, both), 14 recipes, both versions merged; tickets still to be written in part mode.
Files: planning/mods/oxidized_pressure_plates.md, planning/mods/oxidized_pressure_plates.features.json
SPEC: planning/mods/oxidized_pressure_plates.md
REGISTRY: 8 blocks, 0 items, 14 recipes, 0 GUIs
HOOKS: mod_api block parts (entity_inside, tick_block, can_survive), block_signal; no native mixins
CORE: none
OPEN: 4
contract-check OWNER=spec-writer: clean. fleet-tickets CHECK=1: fails with only 'no tickets', since map mode writes none. Outline attributes are empty lists, for part mode to fill.

### 2026-12-28T14:59:31Z · @spec-writer

[spec-writer] done: Part mode done for items, blocks, other, other2: attributes for 8 plates and 8 tickets (820k); fleet-tickets CHECK=1 clean.
Files: planning/mods/oxidized_pressure_plates.md, planning/mods/oxidized_pressure_plates.features.json, planning/mods/oxidized_pressure_plates.parts/blocks.features.json, planning/mods/oxidized_pressure_plates.parts/blocks.md, planning/mods/oxidized_pressure_plates.parts/items.features.json, planning/mods/oxidized_pressure_plates.parts/items.md, planning/mods/oxidized_pressure_plates.parts/other.features.json, planning/mods/oxidized_pressure_plates.parts/other.md, planning/mods/oxidized_pressure_plates.parts/other2.features.json, planning/mods/oxidized_pressure_plates.parts/other2.md, planning/mods/oxidized_pressure_plates.tickets/blocks.json, planning/mods/oxidized_pressure_plates.tickets/items.json, planning/mods/oxidized_pressure_plates.tickets/other.json, planning/mods/oxidized_pressure_plates.tickets/other2.json
STATUS: done
SPEC: planning/mods/oxidized_pressure_plates.md
TICKETS: 8 tickets, 820k tokens, keys depended on in other parts: none (all are in the blocks part)
COUNTS (registered in 3.0.0.18 / outlined): blocks 1 with 8 variants / 8; block items 1 class with 8 variants / the 8 blocks' own; other items none; crafting 8 / 8; smelting 6 / 6; names 8 / 8; creative tab entries 8 / 8; config 1 / 1 (constant, no setting); renderers 1 / 1 (shroud_rendering); entities, tile entities, GUIs, packets, keys, commands, sounds, event handlers, generators, multiblocks: none. 1.2.0.3: block 1, recipe 1, config 1 (block id, not ported), all covered by 3.0.0.18.
HOOKS: mod_api block parts (entity_inside, tick_block, can_survive), block_signal
CORE: none
OPEN: 2 (Q1 licence, for a person; Q4 template, settled by ticket blocks-code)
Four contract tickets instead of two: the check wants each contract file named, features included, so 12 files per folder do not fit one ticket of 6.
No scaffold ticket was written: the crate mods/oxidized_pressure_plates does not exist yet and must be made in step 2 before blocks-content and blocks-code.
The silent plates' missing click has no outlined attribute, because harness.md lists no step that hears a sound; blocks-code tests it in a unit test.

## Resolution

### 2026-12-28T14:51:29Z · @conductor

Map pass: spec and outline of all 8 plates (2 kinds x plain, silent, shrouded, both), 14 recipes, both versions merged; tickets still to be written in part mode.

### 2026-12-28T14:59:31Z · @conductor

Part mode done for items, blocks, other, other2: attributes for 8 plates and 8 tickets (820k); fleet-tickets CHECK=1 clean.

## Reopen Notes — 2026-12-28

_Add rationale for reopening here._
