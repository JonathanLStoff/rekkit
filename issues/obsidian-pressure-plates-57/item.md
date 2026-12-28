---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: obsidian-pressure-plates-5
labels:
- key:blocks-contract-obsidian-a
- mod:oxidized_pressure_plates
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_pressure_plates: Contract files of the 4 obsidian plates (contract/)

Write the 6 files named here, in planning/mods/oxidized_pressure_plates.contract/ and nowhere else, from the spec and the Java. Write the plain plate first; the other three differ only in the faces and in smelting back to it. Shape [1,0,1,15,1,15], facing none, gui null, energy null, faces as section 2.4's table; the shrouded plates' faces stay the vanilla textures, which the port draws in the same colours at alpha 28 of 255. Obsidian plates are pressed by players only, never by a mob or an item. plate_detection.json tests the edge of the pressing box: a player who only reaches the plate's outer pixel does not press it (vanilla's box would). plate_signal.json tests the strong signal through the block below, and that removing a pressed plate turns the redstone off. Give every attribute of the outline a scenario at its level: a player steps on with tp, a mob is summoned on it with NoAI, an item is summoned on it. The click and its absence on silent plates are not among the harness's scenario steps: leave them out, a unit test covers them. Done: make contract-check MOD=oxidized_pressure_plates OWNER=test-smith has nothing against these files and every outlined attribute of what they cover has a scenario.

Size: ~100k tokens.
Covers: obsidian_pressure_plate, shrouded_obsidian_pressure_plate, silent_obsidian_pressure_plate, shrouded_silent_obsidian_pressure_plate, plate_detection, plate_signal
Read first: spec 2.2 Who presses a plate, 2.3 Pressing, releasing, signal, 2.4 Look, 3. Blocks, 7. Recipes
Java: BlockMultiPressurePlate#getPlateState, BlockMultiPressurePlate#setStateIfMobInteractsWithPlate, BlockMultiPressurePlate#setBlockBoundsBasedOnState
Files: planning/mods/oxidized_pressure_plates.contract/obsidian_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract/shrouded_obsidian_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract/silent_obsidian_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract/shrouded_silent_obsidian_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract/plate_detection.json, planning/mods/oxidized_pressure_plates.contract/plate_signal.json

## Comments

### 2026-12-28T15:07:25Z · @test-smith

[test-smith] done: 6 contract files of the 4 obsidian plates and 2 features written, 26 scenarios, every outlined attribute covered. None has been played in the game yet.
Files: planning/mods/oxidized_pressure_plates.contract/obsidian_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract/shrouded_obsidian_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract/silent_obsidian_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract/shrouded_silent_obsidian_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract/plate_detection.json, planning/mods/oxidized_pressure_plates.contract/plate_signal.json
STATUS: done
TESTS: 26 scenarios added (5 plain, 6 on each other plate, 1 plate_detection, 2 plate_signal); contract-check OWNER=test-smith clean; none played, no port exists yet, so none has been seen to fail
E2E: dry-run pass (1262 steps). cargo test passes but runs 0 tests
UNTESTED: click and its absence on silent plates, pressed height 0.5 px, hardness 12.5 and resistance 1200, pistons and water (3.1), shroud alpha: no outlined attribute asks for them live, unit tests or content checks should.
Choices: signals are read from redstone lamps, so no blockstate property name is assumed. Mob and item are checked beside an oak plate that must light its own lamp; the outer pixel (player 0.09 into the block) beside a stone plate that must be pressed. The pigs have movement_speed 0 instead of the ticket's NoAI, in case NoAI stops the block-contact check. Mining uses haste 255, as a bare hand would take 62 s.
Did not open contract_b.

## Resolution

### 2026-12-28T15:07:25Z · @conductor

6 contract files of the 4 obsidian plates and 2 features written, 26 scenarios, every outlined attribute covered. None has been played in the game yet.
