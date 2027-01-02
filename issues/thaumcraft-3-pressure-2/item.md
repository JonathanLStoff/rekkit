---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be1-contract-devices-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Pressure plate, bellows and hungry chest: contract B

Write planning/mods/thaumrust_3.contract_b/<name>.json for arcane_pressure_plate, arcane_bellows, hungry_chest from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~150k tokens.
Covers: arcane_pressure_plate, arcane_bellows, hungry_chest
Read first: spec Arcane Pressure Plate block entity, Arcane Bellows block entity, Hungry Chest block entity
Java: BlockWoodenDevice:153-183, BlockWoodenDevice:254-300, BlockWoodenDevice:437-504, BlockChestHungry:13-48, TileBellows:18-56
Files: planning/mods/thaumrust_3.contract_b/arcane_pressure_plate.json, planning/mods/thaumrust_3.contract_b/arcane_bellows.json, planning/mods/thaumrust_3.contract_b/hungry_chest.json

## Comments

### 2026-12-28T02:02:26Z · @test-smith

[test-smith] done: Contract B written for arcane_pressure_plate (7 scenarios), arcane_bellows (9) and hungry_chest (10); all 16 outlined attributes covered. No scenario has been played in a game yet: the blocks do not exist.
Files: planning/mods/thaumrust_3.contract_b/arcane_pressure_plate.json, planning/mods/thaumrust_3.contract_b/arcane_bellows.json, planning/mods/thaumrust_3.contract_b/hungry_chest.json
STATUS: done
TESTS: 26 scenarios added, none played (no port yet, so none has been seen to fail or pass live). cargo test passes, but it does not read these files.
E2E: dry-run pass; e2e-gen added nothing. The dry run was before the last edit, which only tightened the lamp and facing regexes.
CONTRACT CHECK: make contract-check reads only planning/mods/thaumrust_3.contract, so I ran contract_check.py --contract on a file made of just these three (target/fleet/scratch/pressure2_only.json, attributes copied from the brief). Only 'in the contract, not in the port' is left for each.
SEEN OF THE OTHER COPY: my first make contract-check printed five scenario names from the other writer's contract (two of the bellows, three of the pressure plate). I did not open that folder. After it I changed only the form of the lamp and facing reads, for the checker's placeholder rule; no expectation was changed.
ASSUMED: the bellows' direction is read as the block state facing=<side of the served block>, as setblock leaves it. The Java stores a number in the tile (TileBellows orientation, 2 = north), so the port must use that state name or the scenarios come back to me.
TIMING: 'four boil a crucible after 17 ticks, one after 51' reads after 32 ticks, about 15 to spare on either side; the two-bellows furnace scenario has about 25. A very slow session could miss them.
UNTESTED (unit tests, said in each file's notes): access list and another player's plate (needs a second player), that a refused click sends no message, bats, all sounds, bellows pumping, the chest's lid, inserting from below and extracting by the sides of the hungry chest (vanilla hoppers cannot). The infernal furnace two blocks from a bellows is left to infernal_furnace. No COMMAND NEEDED.

## Resolution

### 2026-12-28T02:02:26Z · @conductor

Contract B written for arcane_pressure_plate (7 scenarios), arcane_bellows (9) and hungry_chest (10); all 16 outlined attributes covered. No scenario has been played in a game yet: the blocks do not e
