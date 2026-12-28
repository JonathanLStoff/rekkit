---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: obsidian-pressure-plates-5
labels:
- key:blocks-contract-mossy-b
- mod:oxidized_pressure_plates
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_pressure_plates: Contract files of the 4 mossy plates (contract_b/)

Write the 6 files named here, in planning/mods/oxidized_pressure_plates.contract_b/ and nowhere else, from the spec and the Java. Write the plain plate first; the other three differ only in the faces and in smelting back to it. Shape [1,0,1,15,1,15], facing none, gui null, energy null, faces as section 2.4's table; the shrouded plates' faces stay the vanilla textures, which the port draws in the same colours at alpha 28 of 255. Mossy plates are pressed by mobs only, never by a player or an item. creative_tab.json and plate_recipes.json hold facts, no scenario: the 8 plates are in the vanilla Redstone tab in section 2.6's order, and the 14 recipes are section 7's (the harness makes every recipe itself). Give every attribute of the outline a scenario at its level: a player steps on with tp, a mob is summoned on it with NoAI, an item is summoned on it. The click and its absence on silent plates are not among the harness's scenario steps: leave them out, a unit test covers them. Done: make contract-check MOD=oxidized_pressure_plates OWNER=test-smith has nothing against these files and every outlined attribute of what they cover has a scenario.

Size: ~100k tokens.
Covers: mossy_pressure_plate, shrouded_mossy_pressure_plate, silent_mossy_pressure_plate, shrouded_silent_mossy_pressure_plate, creative_tab, plate_recipes
Read first: spec 2.2 Who presses a plate, 2.3 Pressing, releasing, signal, 2.4 Look, 3. Blocks, 2.6 Creative tab, 7. Recipes
Java: BlockMultiPressurePlate#getPlateState, BlockMultiPressurePlate#setStateIfMobInteractsWithPlate
Files: planning/mods/oxidized_pressure_plates.contract_b/mossy_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract_b/shrouded_mossy_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract_b/silent_mossy_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract_b/shrouded_silent_mossy_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract_b/creative_tab.json, planning/mods/oxidized_pressure_plates.contract_b/plate_recipes.json

## Comments

### 2026-12-28T15:18:42Z · @test-smith

[test-smith] done: Wrote the 6 contract_b files: 4 mossy plates (31 scenarios), creative_tab and plate_recipes (facts only). Every outlined attribute has a scenario at its level. No scenario has been played live yet.
Files: planning/mods/oxidized_pressure_plates.contract_b/mossy_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract_b/shrouded_mossy_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract_b/silent_mossy_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract_b/shrouded_silent_mossy_pressure_plate.json, planning/mods/oxidized_pressure_plates.contract_b/creative_tab.json, planning/mods/oxidized_pressure_plates.contract_b/plate_recipes.json
STATUS: done
TESTS: 31 scenarios added (7 for the plain plate, 8 for each of the other three), none played: the port has no plates yet, so none has been seen to pass or to fail. contract-check OWNER=test-smith is clean, also with --contract pointed at contract_b; a separate script compared the files with the outline: no attribute without a scenario, no fact that differs. cargo test passes, but only the 1 test that was already there.
E2E: dry-run pass (2718 steps); not confirmed that it includes any contract_b scenario.
NOT RUN: make e2e-gen, although the brief lists it: it writes mods/oxidized_pressure_plates/tests/e2e_actions.json, and the ticket allows the 6 files and nothing else.
UNTESTED: the click and its silence (left to a unit test, as the ticket says); random ticks releasing sooner; the exact sensitive box (0.125 to 0.875, height 0.25); hardness, blast resistance and pistons (not outlined attributes).
ASSUMPTIONS to check on the first live run: the replies of /execute if entity ('Test passed, count: n'), /tp and /item replace that the ctl steps match; that a NoAI mob still triggers the block it is in; that 'break' waits for a slow bare-hand break (haste is given for it). Pressing is read from lamps and redstone wire, so no scenario depends on the port's own property name.
BLINDNESS: contract_b was written from the spec and the Java. I did not open oxidized_pressure_plates.contract/, but the brief printed the names of the 27 scenarios already in it, so I saw those names. I ran contract-compare once, filtered to error lines only: it exited 1 and showed no differences to me; I did not look into why.

## Resolution

### 2026-12-28T15:18:42Z · @conductor

Wrote the 6 contract_b files: 4 mossy plates (31 scenarios), creative_tab and plate_recipes (facts only). Every outlined attribute has a scenario at its level. No scenario has been played live yet.
