---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: nether-ores
labels:
- step:1
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: spec parts C (other)

## Description

## Comments

### 2026-12-27T22:51:32Z · @spec-writer

[spec-writer] done: Last spec pass merged: every registration is outlined, ore_processing and config have tickets, the order and lib.rs ownership are fixed, sections 2.5, 2.6 and 7 corrected; the ticket check is clean.
Files: planning/mods/rusty_nether_ores.md, planning/mods/rusty_nether_ores.features.json, planning/mods/rusty_nether_ores.parts/other.md, planning/mods/rusty_nether_ores.parts/other.features.json, planning/mods/rusty_nether_ores.parts/other2.md, planning/mods/rusty_nether_ores.parts/other2.features.json, planning/mods/rusty_nether_ores.tickets/other.json, planning/mods/rusty_nether_ores.tickets/other2.json, planning/mods/rusty_nether_ores.tickets/blocks2.json, planning/mods/rusty_nether_ores.tickets/entities.json, planning/mods/rusty_nether_ores.tickets/ore_gen2.json
SPEC: planning/mods/rusty_nether_ores.md
TICKETS: 25 in the plan, 2050k tokens; 2 new (other2-tests-a, other2-tests-b, 40k each), 4 changed (entities-armed-ore, entities-hellfish, blocks2-drops, blocks2-hazards) plus ore_gen2-veins.
SAFETY NET (registered/outlined): blocks 33/33; items of its own 0/0; entities 2/2; renderers 2/2; tile entities none; GUIs none; generators 1 (ores and hellfish)/2 features; recipe kinds 5/1 feature (furnace built, 4 machine kinds left out by Q2), crafting recipes none; block overrides 2 kinds/2 features; creative tabs 1/1; settings 29 global + 15 per ore + Overrides/1 feature; packets 0 in 2.3.2B1, 1 in 1.2.1 (fuse sound, not needed); keys, commands, sounds, achievements none. Not ported: UpdateManager, item stack aliases, retrogen, chunk populating events.
WIRING: entities-armed-ore alone edits hooks/src/lib.rs and writes settings.rs; all other hook tickets are after it. The scaffold in mods/rusty_nether_ores already has the module stubs.
NEW TICKETS: the validator requires two contract tickets for any feature that is built, so ore_processing and config could not be folded without them.
HOOKS: spec section 7. CORE: none. OPEN: Q1 (licence, a person).
Issues this settles: nether-ores-put, nether-ores-put-2, nether-ores-correct, nether-ores-say, nether-ores-scaffold, nether-ores-spec-4.

## Resolution

### 2026-12-27T22:51:32Z · @conductor

Last spec pass merged: every registration is outlined, ore_processing and config have tickets, the order and lib.rs ownership are fixed, sections 2.5, 2.6 and 7 corrected; the ticket check is clean.
