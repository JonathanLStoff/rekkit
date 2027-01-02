---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:world-blockbreaker-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Block Breaker: contract (writer A)

Write planning/mods/openblocks.contract/blockbreaker.json (scenarios only) from the spec and the Java: every attribute of blockbreaker in planning/mods/openblocks.features.json gets a scenario at its level. Include the redstone edge (rising breaks once, falling does nothing), the bedrock and hardness -1 refusals, the diamond pickaxe harvest, the one-slot refusing inventory, and the drops into the neighbour. Done: make contract-check is clean for blockbreaker and its level 1 and 3 scenarios are present.

Size: ~40k tokens.
Covers: blockbreaker
Read first: spec blockbreaker
Files: planning/mods/openblocks.contract/blockbreaker.json

## Comments

### 2026-12-30T00:44:53Z · @test-smith

[test-smith] done: blockbreaker contract written: facts (full, facing all, three faces, no GUI, no energy) and 12 scenarios covering all 10 blockbreaker outline attributes; make contract-check reports only 'missing -> content-author' (no port yet).
Files: planning/mods/openblocks.contract/blockbreaker.json
STATUS: done. TESTS: 0 cargo tests (contract mode; no mod code owned). Scenarios: 12 (levels 1, 3, 4). contract-check for blockbreaker: clean apart from 'missing -> content-author' (expected, no port). E2E: not run (contract mode, no build or game). The scenarios read the Java: SIX_DIRECTIONS rotation with ENTITY_ANGLE placement (BlockBlockBreaker ctor), default meta 0 is orientation XN_YN, so orientation.up() is DOWN: the default target is the cell below the breaker (dy-1 from the breaker). Other orientations are not scenario-tested: placing by a player's look is not a step that can choose the orientation. Hardness bug (canBreakBlock passes z for x): the 'hardness is read from the target cell' scenario uses a barrier at the cell (z,0,z) and a stone at the target, so the bug would refuse the stone and the fixed port breaks it, per classic-bug-policy. Falling-edge test places the breaker while the redstone source is already on (no neighbour update at placement), then removes the source: a port that breaks on falling fails. Rising edge breaks once: not tested as 'once' (a neighbour change while powered breaks again in the Java, so no second change is made). UNTESTED (no step can check): (1) 'nothing happens when that cell is not loaded': needs the target outside a loaded chunk, no step places that; (2) 'the active texture shows for 5 ticks': only the photo scenario checks it, from below (look -10) on the bottom face (the UP sprite under the default orientation); drawn run only, region is the whole picture; (3) 'air refused': no observable effect either way, so no scenario; (4) sound (tile.piston.in, 0.5 volume, pitch 0.6-0.75): no audio in harness; a person listens; (5) 'the break event (a cancel breaks nothing)': needs a mod that cancels BreakEvent, not a step; (6) 'connectionless player' and 'break sound and event' (world event 2001): not observable; (7) creative tab: not a step; (8) 'what does not fit stays in the world': the 1728 dirt insert into the chest relies on insert filling 27 full stacks; if insert caps, the chest is not full and the scenario fails for the harness, not the port; (9) GUI test expects the menu closed reply to match 'closed', '"open": false' or 'none': the reply wording is not known; check it in the first drawn run; (10) expect_data '.' only proves a tile entity exists; the activated flag is not saved to NBT (writeToNBT saves only the inventory), so no data check of it. Facts: faces are 'as placed' with top = blockBreaker, bottom = blockBreaker_bottom, side = blockBreaker_side; the active sprite cannot be expressed in the faces keys.

### 2026-12-30T00:47:59Z · @test-smith

[test-smith] done: blockbreaker contract written: facts (full, facing all, three faces, no GUI, no energy) and 12 scenarios covering all 10 blockbreaker outline attributes; make contract-check reports only 'missing -> content-author' (no port yet).
Files: planning/mods/openblocks.contract/blockbreaker.json
STATUS: done. TESTS: 0 cargo tests (contract mode; no mod code owned). Scenarios: 12 (levels 1, 3, 4). contract-check for blockbreaker: clean apart from 'missing -> content-author' (expected, no port). E2E: not run (contract mode, no build or game). Java: BlockBlockBreaker uses BlockRotationMode.SIX_DIRECTIONS with ENTITY_ANGLE placement; meta 0 is orientation XN_YN, so orientation.up() is DOWN: the default target is the cell below the breaker. Other orientations are not scenario-tested (a placement by look cannot choose the orientation with a step). Hardness bug (canBreakBlock passes z for x): the 'hardness is read from the target cell' scenario puts a barrier at the cell (z,0,z) and a stone at the target: the bug refuses the stone, the fixed port breaks it (classic-bug-policy). Falling edge: the breaker is placed while the source is already on (no neighbour update at placement), then the source is removed: a port that breaks on falling fails. 'Rises once' is not tested as 'once': in the Java a neighbour change while powered breaks again, so no second change is made. Each refusal scenario first breaks a stone as a control, then places bedrock or a barrier and makes a new rising edge. UNTESTED (no step can check): (1) 'nothing happens when that cell is not loaded': the target would have to lie outside a loaded chunk, no step places that; (2) 'the active texture shows for 5 ticks': the photo scenario looks from below (look -10) at the bottom face, which under the default orientation shows the UP sprite (active or idle); drawn run only, the region is the whole picture, min_changed 10: a person should confirm the face and the threshold on the first drawn run; (3) 'air refused': no effect either way, so no scenario (it is covered by the bedrock and hardness parts); (4) sound (tile.piston.in, 0.5 volume, pitch 0.6-0.75): no audio in harness, a person listens; (5) 'the break event (a cancel breaks nothing)': needs a mod that cancels BreakEvent, not a step; (6) 'connectionless player' and the world event 2001 (sound, particles): not observable; (7) creative tab: not a step; (8) 'what does not fit stays in the world': the insert of 1728 dirt into the chest relies on insert filling all 27 stacks; if insert caps lower, the chest is not full and that scenario fails in the harness, not in the port; (9) the GUI check expects the menu reply to match 'closed', '"open": false' or 'none': the wording is not known, confirm on the first run; (10) expect_data '.' only proves the tile entity exists: the activated flag is not saved to NBT (writeToNBT saves only the inventory), so no data check of it. Faces: top = blockBreaker, bottom = blockBreaker_bottom, side = blockBreaker_side as placed; the active sprite cannot be named in the faces keys. Registry id: 'openblocks:blockbreaker' (the outline id equals the Java registry name).

### 2026-12-30T00:47:59Z · @conductor

Report filed, status not changed to done: issuectl close openblocks-block-breaker: Error: validation: issue openblocks-block-breaker already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-30T00:44:54Z · @conductor

blockbreaker contract written: facts (full, facing all, three faces, no GUI, no energy) and 12 scenarios covering all 10 blockbreaker outline attributes; make contract-check reports only 'missing -> c
