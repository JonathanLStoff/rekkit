---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:simple-ropeladder-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: ropeladder: contract (writer A)

Write one contract file per name from the Java: shape, facing, face sprites, GUI slots (none here), sprite, stack size, durability, hardness, and a scenario per attribute of planning/mods/openblocks.features.json. Done: the files exist and make contract-check passes for each name.

Size: ~50k tokens.
Covers: ropeladder
Read first: spec ropeladder
Files: planning/mods/openblocks.contract/ropeladder.json

## Comments

### 2026-12-30T00:38:40Z · @test-smith

[test-smith] partial: Not started in substance: the token budget ran out after the ladder, path and scaffolding contracts. planning/mods/openblocks.contract/ropeladder.json is not written; no Java of BlockRopeLadder was read yet.
STATUS: partial. TESTS: 0 (no contract written). E2E: not run. UNTESTED: every ropeladder attribute, since no file exists. Not started: the Java reads and the file. The spec section (planning/mods/openblocks.md, ### ropeladder, read via the brief) gives the facts to check against the Java: class BlockRopeLadder (extends OpenBlock), hardness 0.4, step sound ladder, not opaque, render id OpenBlocks.renderIdFlat drawn by BlockRopeLadderRenderer (one double-sided quad on the facing side, thickness 0.015625, texture = side-0 icon), four directions (FOUR_DIRECTIONS), collision slab 0.0625 thick that living entities hit only from the facing side, selection box 1/64 thick, isLadder always true, drop 1 item (0 with infiniteLadder), placement chain downward while the cell is air (one item each unless infinite; ends at y <= 0, a non-air cell, or a stack of 1), neighbour update breaks it when the cell in front is air and the block above is not a ropeladder, break chains down the rope. Recipe Config.java 555-559 (8 from sts / sts / sts). Setting Config.infiniteLadder (ladder/infiniteMode). Remaining work for a fresh agent: java-show BlockRopeLadder in ranges (the ctor, func_149668_a, func_149743_a, func_149633_g, func_149745_a, afterBlockPlaced, func_149695_a, func_149749_a, isLadder), java-show BlockRopeLadderRenderer for the quad, then write ropeladder.json with shape, facing (horizontal if it turns to the player, else none), faces, gui null, energy null, hardness 0.4, and scenarios per attribute (placement chain, break chain, infinite mode through settings, collision from one side, climb from every side), then make contract-check MOD=openblocks and keep only the ropeladder problems. Note: the ladder-path report (openblocks-ladder-path.json) is done and its contracts pass contract-check apart from the missing port. The conductor should give this bead to a fresh agent.

### 2026-12-30T00:38:40Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-30T00:44:10Z · @test-smith

[test-smith] done: ropeladder contract written: 10 attributes covered by 13 scenarios; contract-check reports no scenario problems for ropeladder.
Files: planning/mods/openblocks.contract/ropeladder.json
TESTS: 13 scenarios added (contract file), pass/fail not run (no code yet). E2E: not run (no mod code; contract-only bead). UNTESTED: the recipe (8 from sts/sts/sts) is in the Java but is not an outlined attribute, so no scenario; the harness's 'use' picks the clicked face, so the four-directions variants are left to Level 1 harness placement. Step formats not confirmed by a live check: save with state pos_y/pos_z, look, expect_value and tp were written from steps.md; if the harness rejects them, the builder's check will say so. Java facts: setblock meta 0 is Orientation XP_YP (FOUR_DIRECTIONS[0]), north() = NORTH, so the shape is [0,0,0,16,16,0.25]. The Java has no explicit depth cap: the chain stops at y<=0 and, without infinite mode, when the stack is 1; the break chain is bounded by y>0 only. The scenario text keeps 'depth bound' as in the outline. Texture: openblocks/textures/blocks/ropeladder.png (one sprite, from the jar). The contract check line for ropeladder is only 'missing -> content-author: in the contract, not in the port', which is expected.

## Resolution

### 2026-12-30T00:44:10Z · @conductor

ropeladder contract written: 10 attributes covered by 13 scenarios; contract-check reports no scenario problems for ropeladder.
