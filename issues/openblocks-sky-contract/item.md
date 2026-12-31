---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:decor-sky-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: sky: contract (writer A)

Write the contract for sky from the Java: shape (empty when active, a cube when inactive), face sprites (sky_inactive), sprite, stack size, hardness, and a scenario per attribute of planning/mods/openblocks.parts/decor.features.json for sky. The normal and inverted items are the two states. Done: the file exists and make contract-check passes for sky.

Size: ~40k tokens.
Covers: sky
Read first: spec sky
Java: BlockSky, ItemSkyBlock
Files: planning/mods/openblocks.contract/sky.json

## Comments

### 2026-12-30T01:03:13Z · @test-smith

[test-smith] done: Writer A wrote planning/mods/openblocks.contract/sky.json: shape full (default state), faces sky_inactive on all sides, item sprite and max_stack 64; 9 scenarios cover all 7 outline attributes; make contract-check names only 'in the contract, not in the port'.
Files: planning/mods/openblocks.contract/sky.json
TESTS: 0 Rust tests (contract only). E2E: not run (no build, per brief). Untestable parts: (1) the inverted tooltip line 'Inverted' (openblocks.misc.inverted) and the iron material: no step reads tooltips or block material; the inverted variant is checked by expect_item, the tooltip is a person's check. (2) Active shape (empty selection box, no model) is checked only indirectly: a player dropped onto an active sky falls to the floor, an inactive one stands on it. (3) The alpha-0 sky show-through is checked by expect_photo against a photo taken before placement; the photo tolerance is the harness's. (4) Hardness: the original sets none (BlockSky and OpenBlock call no setHardness), so the vanilla Block default applies; no number is written. (5) The sky sheet is animated (frametime 8): the check compares frame 0. Item variant representation: the inverted stack is written openblocks:sky[custom_data={inverted:1}] (metadata 1 in the Java); the builder's port must match that data key or the loose match in expect_container/expect_item fails. Sound: none in the original's Java for this block.

### 2026-12-30T01:04:52Z · @test-smith

[test-smith] done: Writer A wrote planning/mods/openblocks.contract/sky.json: shape full (default state), faces sky_inactive on all sides, item sprite and max_stack 64; scenarios cover all 7 outline attributes; make contract-check names only 'in the contract, not in the port'.
Files: planning/mods/openblocks.contract/sky.json
TESTS: 0 Rust tests (contract only). E2E not run (no build, per brief). Untestable parts: (1) the inverted tooltip line 'Inverted' (openblocks.misc.inverted) and the iron material: no step reads tooltips or block material; the inverted variant is checked by expect_item, the tooltip is a person's check. (2) Active shape (empty selection box, no model) is checked only indirectly: a player dropped onto an active sky falls to the floor, an inactive one stands on it. (3) The alpha-0 sky show-through is checked by expect_photo against a photo taken before placement; the photo tolerance is the harness's. (4) Hardness: the original sets none (BlockSky and OpenBlock call no setHardness), so the vanilla Block default applies; no number is written. (5) The sky sheet is animated (frametime 8): the check compares frame 0. Item variant representation: the inverted stack is written openblocks:sky[custom_data={inverted:1}] (metadata 1 in the Java); the port's data key must match that or the loose match in expect_container/expect_item fails. Sound: none in the original's Java for this block.

### 2026-12-30T01:04:53Z · @conductor

Report filed, status not changed to done: issuectl close openblocks-sky-contract: Error: validation: issue openblocks-sky-contract already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-30T01:03:13Z · @conductor

Writer A wrote planning/mods/openblocks.contract/sky.json: shape full (default state), faces sky_inactive on all sides, item sprite and max_stack 64; 9 scenarios cover all 7 outline attributes; make c
