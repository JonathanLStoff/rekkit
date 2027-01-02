---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: obsidian-pressure-plates-5
labels:
- key:blocks-contract-obsidian-b
- mod:oxidized_pressure_plates
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_pressure_plates: Contract files of the 4 obsidian plates (contract_b/)

Write the 6 files named here, in planning/mods/oxidized_pressure_plates.contract_b/ and nowhere else, from the spec and the Java. Write the plain plate first; the other three differ only in the faces and in smelting back to it. Shape [1,0,1,15,1,15], facing none, gui null, energy null, faces as section 2.4's table; the shrouded plates' faces stay the vanilla textures, which the port draws in the same colours at alpha 28 of 255. Obsidian plates are pressed by players only, never by a mob or an item. plate_detection.json tests the edge of the pressing box: a player who only reaches the plate's outer pixel does not press it (vanilla's box would). plate_signal.json tests the strong signal through the block below, and that removing a pressed plate turns the redstone off. Give every attribute of the outline a scenario at its level: a player steps on with tp, a mob is summoned on it with NoAI, an item is summoned on it. The click and its absence on silent plates are not among the harness's scenario steps: leave them out, a unit test covers them. Done: make contract-check MOD=oxidized_pressure_plates OWNER=test-smith has nothing against these files and every outlined attribute of what they cover has a scenario.

Size: ~100k tokens.
Covers: obsidian_pressure_plate, shrouded_obsidian_pressure_plate, silent_obsidian_pressure_plate, shrouded_silent_obsidian_pressure_plate, plate_detection, plate_signal
Read first: spec 2.2 Who presses a plate, 2.3 Pressing, releasing, signal, 2.4 Look, 3. Blocks, 7. Recipes
Java: BlockMultiPressurePlate#getPlateState, BlockMultiPressurePlate#setStateIfMobInteractsWithPlate, BlockMultiPressurePlate#setBlockBoundsBasedOnState
Files: planning/mods/oxidized_pressure_plates.contract_b/obsidian_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract_b/shrouded_obsidian_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract_b/silent_obsidian_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract_b/shrouded_silent_obsidian_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract_b/plate_detection.json, planning/mods/oxidized_pressure_plates.contract_b/plate_signal.json

## Comments

### 2026-12-28T15:13:38Z · @test-smith

[test-smith] done: Wrote the 6 contract_b files: the 4 obsidian plates, plate_detection and plate_signal, 30 scenarios covering every outlined attribute. No scenario has been played or compiled by the harness yet.
Files: planning/mods/oxidized_pressure_plates.contract_b/obsidian_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract_b/shrouded_obsidian_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract_b/silent_obsidian_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract_b/shrouded_silent_obsidian_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract_b/plate_detection.json, planning/mods/oxidized_pressure_plates.contract_b/plate_signal.json
STATUS: done
TESTS: 30 scenarios added, none played (no port exists), none seen to fail yet. contract-check OWNER=test-smith: nothing against these files, also on a scratch outline with only contract_b merged in (each attribute has a scenario of its level). cargo test: 1 passed (the crate's existing test).
E2E: make e2e-mod DRY_RUN=1 passes, but its report holds none of these scenarios: it does not plan contract_b. So the steps' syntax is checked only against planning/harness.md until the merge; run the dry run again after contract-compare ARGS=--merge.
NOT RUN: make e2e-gen, because it writes mods/oxidized_pressure_plates/tests/e2e_actions.json and the ticket limits edits to contract_b/.
UNTESTED: the click and its absence on silent plates (ticket: a unit test); 'last player' with two players, the harness has one; spectators and the bat (section 2.2, not outlined attributes); the shroud's alpha.
INDEPENDENCE: I never opened the other writer's folder, but saw two things from it. The brief listed its 26 scenario names before I wrote anything. And I ran make contract-compare ARGS=--help to see its options; it ran the comparison instead, after my files were written. It reported 6 differences, all the 'spec' field that only A gives; I changed nothing after it. That field repeats the outline, so A's value can stand.
DESIGN: signals are read from redstone lamps, so no block state name of the port is assumed. The cow and the item are tested twice: alone they do not press, and after a player leaves they do not hold the plate down. That second look does not depend on a NoAI mob triggering the plate. plate_detection puts the player 0.095 into the block on each side (plate edge 0.0625, getSensitiveAABB 0.125) and a vanilla stone plate as control must light there; 0.16 in must press. Bare-hand mining uses Haste 255 only to shorten the minute that hardness 12.5 takes.

## Resolution

### 2026-12-28T15:13:38Z · @conductor

Wrote the 6 contract_b files: the 4 obsidian plates, plate_detection and plate_signal, 30 scenarios covering every outlined attribute. No scenario has been played or compiled by the harness yet.
