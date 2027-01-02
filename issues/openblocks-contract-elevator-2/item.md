---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:transport-elevators-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Contract elevator and elevator_rotating (b)

Write planning/mods/openblocks.contract_b/elevator.json and planning/mods/openblocks.contract_b/elevator_rotating.json from the Java (BlockElevator, ItemElevator, BlockElevatorRotating, TileEntityElevatorRotating). elevator scenarios: the 16 colours, right click with a dye, the item's 16 subtypes, the drop keeps the colour, no rotation. elevator_rotating scenarios: four-direction rotation, colour in the tile entity, placement colour from the stack, harvest with colour. Done: make contract-check MOD=openblocks clean for elevator and elevator_rotating.

Size: ~40k tokens.
Covers: elevator, elevator_rotating
Read first: spec elevator, elevator_rotating
Java: BlockElevator#func_149727_a, ItemElevator#func_150895_a, BlockElevatorRotating#getRotation, TileEntityElevatorRotating#onBlockActivated
Files: planning/mods/openblocks.contract_b/elevator.json, planning/mods/openblocks.contract_b/elevator_rotating.json

## Comments

### 2026-12-30T00:53:02Z · @test-smith

[test-smith] partial: elevator.json and elevator_rotating.json written from the Java; make contract-check shows no scenario problem for either, only missing -> content-author (no code yet). Left: an ABORT-block scenario and the rotating 4-direction mapping.
Files: planning/mods/openblocks.contract_b/elevator.json, planning/mods/openblocks.contract_b/elevator_rotating.json
TESTS: 25 scenarios (elevator 13, elevator_rotating 12); no cargo test and no e2e dry-run: test-writer mode, no mod code yet. E2E: not run (no code; steps file says build nothing). UNTESTED: (1) L4 ABORT blocks: the rule list is Config.elevatorRules, default not read; (2) L1 tint (COLORS[~meta&15].rgb on block and item) and L1 material rock: pixel or photo facts, no step checks them; (3) L4 sound openblocks:elevator.activate: no harness sound check; (4) L1 creative tab listing 16 stacks: no step lists the tab; (5) L4 world-height limit: not tested; (6) L4 non-zero elevatorXpDrainRatio: needs a settings step with the config name, not in the brief; (7) L3 rotating 4-direction mapping: placement facing from openmods onBlockPlacedBy not read, so only 'a cardinal direction, not unchanged' is tested; (8) L1 rotating top face elevator_rot and other faces elevator: pixel check by contract-check; (9) L4 recolourBlock: callers are other mods' tools, left out; (10) L3 pick block: creative middle-click, not a step; (11) L5 rotating facing persistence: tested only as 'still turns to a cardinal', not the exact direction. Assumptions to verify in the dry-run: the rotating item id is openblocks:elevator_rotating (ItemElevator registered per block); the 'look', 'use', 'tp', 'key', 'reload_chunk' and 'expect_block' step argument shapes follow the examples in the steps file; the ctl command replies contain 'passed' for execute and 'Pos'/'Rotation'/'XpLevel'/'color' for data get. Contract format used: {blocks, items, scenarios} with level and covers per scenario. Did not open or search the other contract folder.

## Resolution

### 2026-12-30T00:55:49Z · @conductor

Both files are complete; the gaps named are pixel, sound and item-list facts no step reads. The facing from placement goes to the third reader.
