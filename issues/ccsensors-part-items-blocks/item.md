---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: acceptably-dirty-gold
related: ['@ccsensors-1-spec']
labels:
- mod:ccsensors
- role:spec-writer
- step:1
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Spec part: items and blocks

## Description

spec-writer, part mode, two small parts in one pass. Part lists: target/fleet/parts/ccsensors/items.txt (assets/decompiled/ccSensors-client-MC125-B017pr1, 4 files, 220 lines) and target/fleet/parts/ccsensors/blocks.txt (1 file, 373 lines). Writes planning/mods/ccsensors.tickets/items.json and blocks.json and their sections of the spec.

## Comments

### 2026-12-29T22:47:30Z · @spec-writer

[spec-writer] done: Items and blocks parts written: spec 3.1-3.4 and 4.1-4.3, 32 contract files with all attributes, 21 tickets.
Files: planning/mods/ccsensors.md, planning/mods/ccsensors.features.json, planning/mods/ccsensors.contract/ (32 files), planning/mods/ccsensors.tickets/blocks.json, planning/mods/ccsensors.tickets/items.json
REGISTRY: blocks 2 registered / 2 outlined; items 30 / 30 (7 chips, 11 transmitter, 12 sensor cards incl. Magic); recipes 21 shaped + 2 furnace. contract-check: 32 problems left, all 'in the contract, not in the port'; spec-writer 0. TICKETS: blocks 6 (630k), items 15 (1120k); keys used in other parts: block_entities-sensor-hooks, block_entities-controller-hooks, block_entities-screen-art. fleet-tickets CHECK=1: none of the remaining problems is in blocks.json or items.json. No scenario has been played. CORE: nothing new. HOOKS: should_redstone_wire_connect_to added to those in section 9. Corrected from the map: controller item sprites (50 and 16), module cards do not go in by a click except Proximity, explosion 'dupe' is a zero-size stack (read, not played). Forge's meaning of onItemUseFirst's true, particle colour and particle side are from 1.2.5 knowledge, not in the archive. Not in any scenario: dust, tooltip, explosion drops. The contracts of the two blocks also hold the block_entities worker's scenarios: gen.py in scratch would overwrite them, do not rerun it.

## Resolution

### 2026-12-29T22:47:30Z · @conductor

Items and blocks parts written: spec 3.1-3.4 and 4.1-4.3, 32 contract files with all attributes, 21 tickets.
