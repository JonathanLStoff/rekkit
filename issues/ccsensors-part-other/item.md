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

# ccrustsensors: Spec part: other (after the rest are merged)

## Description

spec-writer, part mode, last. Part list: target/fleet/parts/ccsensors/other.txt (assets/decompiled/ccSensors-client-MC125-B017pr1, 34 files, 3,935 lines: api, network, every sensor module) plus the loose Lua programs, APIs and help files in assets/tekkit/client/mods/ccSensors/, which the part list does not name. Only after make spec-merge MOD=ccrustsensors. Writes planning/mods/ccsensors.tickets/other.json and its sections of the spec; says whether the mod has entities, structure gen, biome gen, ore gen, mobs or multiblocks.

## Comments

### 2026-12-29T22:55:28Z · @spec-writer

[spec-writer] partial: All spec sections of the part are written. Attributes, feature contracts, tickets, ordering edits and the ticket check are not done: the token hook stopped the work at 215k of context.
Files: planning/mods/ccsensors.md
DONE: spec sections 2.1, 2.4 (2.4.1, 2.4.2), 2.5 (2.5.1-3), 2.6 (2.6.1-4), 2.7, 2.8 (2.8.1), 2.10 (2.10.1-6), 2.12, 2.14, 9.2, rows in 3.4, question Q10; two 'other part' notes in 2.2.1 and 2.3.2/2.3.3 answered. Section 2.13 was already complete and is unchanged.

LEFT 1, features.json: attributes for sensor_network, reading_engine, basic_modules, machine_modules, disabled_modules, card_registry, settings, lua_files, packets, magic_module, and planning/mods/ccsensors.contract/<feature>.json with a scenario each (shape: id, spec, attributes 'L4: text', scenarios with for/level/covers/steps; as rusty_nether_ores). Lua scenarios: copy the rig of sensor_controller.json ('tells a program a sensor's place'): computer 0,0,0, controller 1,0,0, sensor 4,0,0, with ['computercraft'], answer read from the computer's label; a different card colour per scenario. Planned attributes: network: New gives lowest free channel and a freed one again; a removed sensor is forgotten; rejoins after chunk reload. engine: cube as wide as the range; clamp at 10; target text name,x,y,z; TargetInfo is 5 pairs; only the chosen target; getSensorReading2 reads probe and target; no target in words. basic: sea level and players; rain and daytime; biome 6 pairs; InventoryInfo (5 stone in a chest: 26, 1, 27, 5); InventoryContent 5*...stone@0; Proximity pig health 10; Players only. machine: one per mod with that mod in 'with' (engine_wood, tank 16000, batbox tier 1 and 40000, reactor heat and 1 chamber, battery_box, cpu 8192, energy_condenser). disabled: APS and TC2 refused by the slot. registry: shortname World, cardtype Blank Sensor Card on a new sensor, probes text. settings: max_sensor_range shortens a look. lua: sensors API, sensorsData, sensorsUI, each program by photo. packets: typed name and chosen probe reach a program. magic: a right-click changes nothing. Test nothing of Q1, Q3, Q4, Q7-Q10.

LEFT 2, planning/mods/ccsensors.tickets/other.json. Plan: test-smith pairs a and b (contract / contract_b): other-tests-program (controller_peripheral, lua_files, packets), other-tests-screens (block_screens, sensornet_screen, settings), other-tests-engine (sensor_network, reading_engine, basic_modules, card_registry), other-tests-modules (machine_modules, disabled_modules, magic_module). Code: other-reading (pure: src/network.rs, src/reading.rs, src/modules.rs, src/lib.rs; after block_entities-calls), other-network-hooks (hooks/src/network.rs, settings.rs, hooks lib.rs), other-reading-hooks (hooks/src/reading.rs, reading/world.rs, inventory.rs, proximity.rs), other-machine-hooks (hooks/src/reading/machines.rs, src/modules.rs; also covers disabled_modules, magic_module), other-lua-apis (3 files), other-lua-programs (console, dashboards), other-lua-small (small programs, help), all under mods/ccsensors/hooks/lua/. controller-peripheral compiles the 14 Lua files in, so it needs them first. Each code ticket comes after both test tickets of every feature it covers.

LEFT 3, ordering edits in block_entities.json, `after` only. In the bead: every block_entities-* after blocks-scaffold; those building the two blocks after blocks-tests-blocks-a and -b; state after items-cards-logic. The lead allowed three more by message: (1) the other-tests-* pairs on the tickets whose features need them, (2) block_entities-sensor-hooks after the network hooks ticket, (3) block_entities-sensor-screen after the reading hooks ticket. NONE of these edges is added yet. A controller-peripheral edge to the Lua tickets is NOT covered by that permission: ask, or have the Lua tickets named another way.

LEFT 4: make fleet-tickets MOD=ccrustsensors CHECK=1. Last run, before any edit: 30 problems, all still open (8 lib.rs order, 14 missing contract tickets, 8 uncovered features).

COUNTS, registered / outlined: blocks 2/2, items 30/30, entities 0/0, live screens 3/3 (not recounted by me, from the outline), sensor modules 11/11 (10 plus Magic behind reflect; the ComputerCraft module is never registered, listed as dead), Lua files 13/13 (3 APIs, 10 programs) and 3 help texts made into 1. The mod has no entities, structure, biome or ore generation, mobs or multiblocks.

NOT VERIFIED: meanings of obfuscated names are marked inferred in the spec; IC2 store tiers, capacities and outputs are from memory, not from our port's constants; the 'Kept as' columns come from struct fields and a few key lists in our ports, not from running them; whether IC2's reactor had a field `maxheat`.

OPEN QUESTIONS: Q1, Q3, Q4, Q5, Q6, Q7, Q8, Q9 unchanged. New Q10: small wrong readings that are neither crash nor dupe (Animals gives 'bla', double chest twice, EE TargetInfo without relays, reactor size counts chambers, maxheat).

### 2026-12-29T23:07:36Z · @spec-writer

[spec-writer] done: The part is finished: attributes for 11 features (10 of this part plus sensornet_screen), 10 feature contracts with 43 scenarios, 15 tickets in other.json, ordering edits. fleet-tickets CHECK=1: '45 tickets for ccrustsensors: sizes, roles, order, shared files and coverage are fine.' No scenario has been played in the game.
Files: planning/mods/ccsensors.md, planning/mods/ccsensors.features.json, planning/mods/ccsensors.tickets/other.json, planning/mods/ccsensors.tickets/block_entities.json, planning/mods/ccsensors.contract/sensor_network.json, planning/mods/ccsensors.contract/reading_engine.json, planning/mods/ccsensors.contract/card_registry.json, planning/mods/ccsensors.contract/settings.json, planning/mods/ccsensors.contract/basic_modules.json, planning/mods/ccsensors.contract/machine_modules.json, planning/mods/ccsensors.contract/disabled_modules.json, planning/mods/ccsensors.contract/magic_module.json, planning/mods/ccsensors.contract/lua_files.json, planning/mods/ccsensors.contract/packets.json
TICKETS: 8 test-smith (4 a/b pairs: program, screens, engine, modules), 7 code (other-reading, network-hooks, reading-hooks, machine-hooks, lua-apis, lua-programs, lua-small). Only `after` changed in block_entities.json, within the kinds of edge the lead allowed.

LEAD MUST DO: block_entities-controller-peripheral compiles in the Lua files, so it needs other-lua-programs and other-lua-small in its `after`. That edge was outside the permission, so it is NOT there and CHECK=1 does not notice; the Lua tickets' descriptions say it.

NOT WRITTEN: contract files for controller_peripheral, block_screens, sensornet_screen (other-tests-program-a and other-tests-screens-a write them); the first two still have no attributes of their own, the blocks' contracts hold the related ones.

CHECKED BY FILES ONLY: contract-check OWNER=test-smith has nothing against the contracts. Weak or unproved: consoles, dashboards and help are proved by photo with guessed pixel thresholds, which a printed error could pass too; the small programs are read by wrapping term.write, assumed to work in our ComputerCraft port; click points of the screens are the outline's. The lua contracts reset range and target after use because Q4 may leave them shared.

The mod has no entities, structures, biome or ore generation, mobs or multiblocks. Counts and unverified facts of the spec: as in the earlier partial report. OPEN QUESTIONS for a person: Q1, Q3 to Q10.

## Resolution

### 2026-12-29T23:07:36Z · @conductor

The part is finished: attributes for 11 features (10 of this part plus sensornet_screen), 10 feature contracts with 43 scenarios, 15 tickets in other.json, ordering edits. fleet-tickets CHECK=1: '45 t
