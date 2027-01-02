---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:world-block_placer-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Block Placer: contract (writer A)

Write planning/mods/openblocks.contract/block_placer.json (scenarios only) from the spec and the Java: every attribute of block_placer gets a scenario at its level. Include the rising edge using the first non-empty slot, the refusal on a solid target, a bucket that empties, a block item that shrinks, and a refused use that leaves the stack. Done: make contract-check is clean for block_placer.

Size: ~40k tokens.
Covers: block_placer
Read first: spec block_placer
Files: planning/mods/openblocks.contract/block_placer.json

## Comments

### 2026-12-30T00:46:41Z · @test-smith

[test-smith] done: block_placer contract written: facts (full, facing all, three faces, 9-slot GUI 176x167 with slots at 62/80/98 x 18/36/54) and 10 scenarios covering all 8 block_placer outline attributes; make contract-check reports only 'missing -> content-author' (no port yet).
Files: planning/mods/openblocks.contract/block_placer.json
STATUS: done. TESTS: 0 cargo tests (contract mode; no mod code owned). Scenarios: 10 (levels 1, 2, 3, 4). contract-check for block_placer: clean apart from 'missing -> content-author'. E2E: not run (contract mode). Java read: setRedstoneSignal acts only on a change to true with a non-empty inventory; placeBlock() sends event 2 with the first non-empty slot; placeBlock(int) returns early when the target is loaded, not air and not replaceable; the use puts the held block into the target cell (the target is replaceable, so ItemBlock places in place); the result replaces the slot. The '[' in regexes: expect_block regexes carry '[^a-z]' so they count as reads. The neighbour-change-while-powered case (target removed while the redstone stays on) is Java-consistent: no edge, nothing placed; the rising edge scenario tests it. Registry id: the contract uses 'openblocks:block_placer' (the outline id); the Java registers 'blockPlacer' (lang tile.openblocks.blockPlacer.name). If the port registers 'blockPlacer' instead, the scenarios' ids need the builder's choice: a person decides. Not testable: (1) 'the event cancel or a DENY refuses' (needs a mod listener on PlayerInteractEvent or a DENY, no step); (2) 'the item's own use follows' beyond the bucket and block item (only those two are played); (3) 'creative tab': not a step; (4) 'no fluid' and 'no energy': contract energy null, no step reads a fluid tank; (5) 'a refused use' by the item's own use (e.g. an item that returns false): not played, the solid-target refusal covers the refused path; (6) the GUI slot positions: the 'menu slots' reply only proves the screen is open; the harness checks the layout from the gui facts; (7) textures: the scenario is a photo with min_colors 8 on the placer from above (look -10): it proves it is drawn, not the exact sprite on each face: the pixel check of faces does that via contract-check; (8) L5 persistence is not an outline attribute of this block, so no reload_chunk scenario was written: a person may want one (the test-levels table asks for level 5 on blocks with a GUI). Default orientation (meta 0, SIX_DIRECTIONS XN_YN) makes the target the cell below, as for the breaker.

### 2026-12-30T00:48:02Z · @test-smith

[test-smith] done: block_placer contract written: facts (full, facing all, three faces, 9-slot GUI 176x167 with slots at 62/80/98 x 18/36/54) and 10 scenarios covering all 8 block_placer outline attributes; make contract-check reports only 'missing -> content-author' (no port yet).
Files: planning/mods/openblocks.contract/block_placer.json
STATUS: done. TESTS: 0 cargo tests (contract mode; no mod code owned). Scenarios: 10 (levels 1, 2, 3, 4). contract-check for block_placer: clean apart from 'missing -> content-author'. E2E: not run (contract mode). Java: setRedstoneSignal acts only on a change to true with a non-empty inventory; placeBlock() sends event 2 with the first non-empty slot; placeBlock(int) returns early when the target is loaded, not air and not replaceable; the use places the held block into the target cell (a replaceable target is placed in place, as vanilla ItemBlock does); the returned stack replaces the slot. Each expect_block regex carries '[^a-z]' so it counts as a read. A neighbour change while the source stays on does nothing (no edge): the rising-edge scenario tests it. Registry id: the contract uses 'openblocks:block_placer' (the outline id); the Java registers 'blockPlacer' (lang tile.openblocks.blockPlacer.name). A person decides which id the port uses; the scenarios follow the outline. Not testable: (1) 'the event cancel or a DENY refuses' (needs a mod listener on PlayerInteractEvent or a DENY, no step); (2) the item's own use beyond the bucket and block item: only those two are played; (3) creative tab: not a step; (4) 'no fluid' and 'no energy': contract energy null; no step reads a fluid store; (5) a refused use by the item's own use (an item returning false): not played, the solid-target refusal covers the refused path; (6) GUI slot positions: the 'menu slots' reply only proves the screen is open; the harness checks the layout from the gui facts; (7) textures: the photo scenario (placer at [0,2,0], look -10) with min_colors 8 proves it is drawn (no magenta), not the exact sprite on each face: contract-check's pixel comparison does that; (8) L5 persistence is not an outline attribute of this block: no reload_chunk scenario was written, although the test-levels table asks for one on a block with a GUI. Default orientation (meta 0, SIX_DIRECTIONS) makes the target the cell below, as for the breaker.

### 2026-12-30T00:48:02Z · @conductor

Report filed, status not changed to done: issuectl close openblocks-block-placer: Error: validation: issue openblocks-block-placer already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-30T00:46:41Z · @conductor

block_placer contract written: facts (full, facing all, three faces, 9-slot GUI 176x167 with slots at 62/80/98 x 18/36/54) and 10 scenarios covering all 8 block_placer outline attributes; make contrac
