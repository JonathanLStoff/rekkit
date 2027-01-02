---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:transport-elevators-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Contract elevator and elevator_rotating (a)

Write planning/mods/openblocks.contract/elevator.json and planning/mods/openblocks.contract/elevator_rotating.json from the Java (BlockElevator, ItemElevator, BlockElevatorRotating, TileEntityElevatorRotating). elevator scenarios: the 16 colours, right click with a dye, the item's 16 subtypes, the drop keeps the colour, no rotation. elevator_rotating scenarios: four-direction rotation, colour in the tile entity, placement colour from the stack, harvest with colour. Done: make contract-check MOD=openblocks clean for elevator and elevator_rotating.

Size: ~40k tokens.
Covers: elevator, elevator_rotating
Read first: spec elevator, elevator_rotating
Java: BlockElevator#func_149727_a, ItemElevator#func_150895_a, BlockElevatorRotating#getRotation, TileEntityElevatorRotating#onBlockActivated
Files: planning/mods/openblocks.contract/elevator.json, planning/mods/openblocks.contract/elevator_rotating.json

## Comments

### 2026-12-30T00:53:05Z · @test-smith

[test-smith] done: elevator.json (block plus ItemElevator item, 12 attributes, 16 scenarios) and elevator_rotating.json (10 attributes, 11 scenarios) written from the Java; contract-check names no scenario problem except one attribute no step can reach (rotating recolourBlock), left out as a note.
Files: planning/mods/openblocks.contract/elevator.json, planning/mods/openblocks.contract/elevator_rotating.json
TESTS: 27 scenarios added (16 elevator, 11 elevator_rotating); pass/fail not run (contract mode, no mod code yet).
E2E: not run (contract mode; no mod code exists).
UNTESTED: (1) elevator_rotating 'recolourBlock on the server sets the colour and syncs' (L4): only the paint and recolour tools of other groups call it; no step can reach it, so it is left out and shows as uncovered in make contract-check. Decide whether that tool's contract covers it. (2) elevator 'registered ... in the creative tab': the creative list is not readable by a step; the 16 subtypes are tested by hold and ctl inventory. (3) elevator 'material rock': no step reads the mining material; the tint part is tested by a photo diff (white against red). (4) elevator 'stops at ABORT blocks': the ABORT list is config (ElevatorBlockRules, Config.elevatorRules) and no step sets it; the count and world-height parts are tested. (5) elevator 'a non-zero ratio takes XP unless creative': config only; the default free case is tested in survival. (6) sound openblocks:elevator.activate: no audio in the harness; named in the teleport scenario's covers, the teleport part tested. (7) 'one picked at random when several' dye names: random; the single-dye case is tested. (8) rotating pick block: no pick-block step; harvest by setblock destroy is tested. Notes for the builder: expect_block regexes use [^a-z_]<colour>[^a-z_] so light_blue does not match blue; the block state property name is the builder's choice, the regexes need only the colour word. Assumptions to verify at build: use of an item on a block places it on the clicked face (north face gives [0,0,-1]); 'shift' and 'space' key names as on the steps page; data get entity Rotation[0] gives the yaw as a number; ColorMeta vanillaBlockId is 15 minus ordinal (RED 14, BLUE 4, BLACK 15); a rotating block placed by a player facing south (yaw 0) gets orientation XN_YP whose north() is SOUTH, so the teleport yaw is 180 (Java getYaw); setblock gives metadata 0 and no scenario depends on it.

## Resolution

### 2026-12-30T00:53:06Z · @conductor

elevator.json (block plus ItemElevator item, 12 attributes, 16 scenarios) and elevator_rotating.json (10 attributes, 11 scenarios) written from the Java; contract-check names no scenario problem excep
