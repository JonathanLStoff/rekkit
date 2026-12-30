---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be1-contract-devices-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Pressure plate, bellows and hungry chest: contract A

Write planning/mods/thaumrust_3.contract/<name>.json for arcane_pressure_plate, arcane_bellows, hungry_chest from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~150k tokens.
Covers: arcane_pressure_plate, arcane_bellows, hungry_chest
Read first: spec Arcane Pressure Plate block entity, Arcane Bellows block entity, Hungry Chest block entity
Java: BlockWoodenDevice:153-183, BlockWoodenDevice:254-300, BlockWoodenDevice:437-504, BlockChestHungry:13-48, TileBellows:18-56
Files: planning/mods/thaumrust_3.contract/arcane_pressure_plate.json, planning/mods/thaumrust_3.contract/arcane_bellows.json, planning/mods/thaumrust_3.contract/hungry_chest.json

## Comments

### 2026-12-28T02:02:19Z · @test-smith

[test-smith] done: Contract A written for arcane_pressure_plate, arcane_bellows and hungry_chest: 23 scenarios covering every outlined attribute. contract-check lists nothing missing in this copy; no scenario has been played, as the blocks do not exist yet.
Files: planning/mods/thaumrust_3.contract/arcane_pressure_plate.json, planning/mods/thaumrust_3.contract/arcane_bellows.json, planning/mods/thaumrust_3.contract/hungry_chest.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 23 scenarios added (plate 7, bellows 7, hungry chest 9), none run in a game and none seen to fail yet: the port has no such blocks. cargo test passes (existing tests only; no Rust test added).
E2E: dry-run pass. contract-check still reports the three as 'in the contract, not in the port', which is the builder's work. test-gaps names none of the three.
E2E_ACTIONS (not in the ticket's file list, but e2e-gen writes it and the role checks its drafts): e2e-gen drafted a bellows entry aimed at stone, netherrack and fire too; cut to furnace and crucible, the ones the Java allows. Confirmed the hungry chest's sided entry. Drafts of other blocks and items left as they were.
UNTESTED in play, unit tests needed: other players and key holders ('0' may step, '1' may also change the setting), which need a second player; plate sprites #56 and #57 by setting; bats ignored by the plate; all sounds; bellows pump motion; chest lid motion; warded plate unbreakable, no drop and restored, and what allow_warded_stone off changes; bellows on an infernal furnace two blocks away (no outlined attribute).
COMMAND NEEDED: none.
JAVA AGAINST THE SPEC OR EXPECTATION: (1) the plate senses 4 pixels up (0.25), the spec's '4 high' has no unit. (2) The hungry chest's outline is a full block (its constructor sets no bounds); only its collision box is inset. (3) Setting 1 reacts to living things only, so a dropped item does nothing. (4) Bellows between two servable blocks turn by the fixed order north, south, west, east, not to the one clicked.
ASSUMPTIONS A LIVE RUN MAY CORRECT: bellows direction is read as the state property 'facing'; 27 stacks are filled with repeated insert steps, one stack each; the stranger is the player at a plate placed by /setblock, which stores no owner.
The other copy (contract_b) was not opened or searched. The files were written by target/fleet/progress/thaumcraft-3-pressure.gen.py, which is scratch and can be deleted.

## Resolution

### 2026-12-28T02:02:19Z · @conductor

Contract A written for arcane_pressure_plate, arcane_bellows and hungry_chest: 23 scenarios covering every outlined attribute. contract-check lists nothing missing in this copy; no scenario has been p
