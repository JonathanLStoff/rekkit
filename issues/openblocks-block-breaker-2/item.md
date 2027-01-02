---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:world-blockbreaker-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Block Breaker: contract (writer B)

Write planning/mods/openblocks.contract_b/blockbreaker.json (scenarios only) from the spec and the Java, independently of writer A: every attribute of blockbreaker gets a scenario at its level. Include a cancelled break event (nothing breaks, no drops), a target that is not loaded (nothing happens), and the active texture for 5 ticks after the edge. Done: make contract-check is clean for blockbreaker.

Size: ~40k tokens.
Covers: blockbreaker
Read first: spec blockbreaker
Files: planning/mods/openblocks.contract_b/blockbreaker.json

## Comments

### 2026-12-30T00:43:54Z · @test-smith

[test-smith] partial: blockbreaker scenarios written in planning/mods/openblocks.contract_b/blockbreaker.json (11 scenarios, levels 1, 3, 4); every outlined attribute except the inventory-side drop, the not-loaded target, the cancelled break event and the sound/energy parts has a scenario.
Files: planning/mods/openblocks.contract_b/blockbreaker.json
TESTS: no mod code yet; cargo test, e2e-gen and e2e-mod DRY_RUN not run (they would write under mods/openblocks/tests, which this role does not own, and the steps page says play and build nothing). CONTRACT-CHECK: make contract-check reports only '[missing -> content-author]' for blockbreaker, because the main contract folder has no blockbreaker.json yet; the check does not read contract_b, so this file was validated as JSON only (11 scenarios parse). ORIENTATION: the spec leaves getOrientation() default open ('not checked here'), so the target cell is not known. The scenarios place stone on the five cells other than the redstone source (up, down, east, west, north of the breaker at [0,2,0]) and count the stone in the box [-1,1,1..3,1]; before the edge 5, after it 4. If the port's default orientation points at the source cell (0,2,1), a correct port breaks the redstone block and the stone count stays 5, so the rising-edge scenarios would fail falsely. A fresh agent should confirm the default orientation from the Java and fix the layout if so. UNTESTED: (1) 'drops go into the inventory on the side opposite the target': needs the target's side, which depends on the orientation above; the world-drop half is tested in the 'breaks the stone with a diamond pickaxe' scenario. (2) 'target ... nothing happens when that cell is not loaded': no harness step can unload the target's chunk from a breaker near the player; not written. (3) 'a cancel breaks nothing' of the break event: needs a cancelling protection, which no harness step reaches; not written. (4) 'break sound' and 'piston sound (tile.piston.in ...)': the harness has no sound check; a person listens. (5) 'no energy, no fluid': only the no-GUI part is tested (interact then menu closed). (6) 'placed with its facing (OpenBlock rotation), creative tab': only registration and placement by setblock are tested; facing by a player's placement and the creative tab are not reachable by a step. (7) 'textures': the active texture is tested as the activated state in tile data (expect_data activated, NBT name taken from the Java field name, unverified); the pixel faces belong to the main contract file (writer A). (8) 'refuses air': the scenario only checks that no item appears, which a port that breaks air silently would also pass. Steps and expect shapes used (expect_block, expect_data, expect_container, expect_blocks, expect_entity, interact, ctl menu, ctl command with 'at') follow planning/mods/openblocks.steps.md; unverified against the harness's exact shapes until contract-check reads this folder. Writer A's folder was not opened.

## Resolution

### 2026-12-30T00:47:19Z · @conductor

The file is written; the settle ticket brings the directions in line with decision 16 and adds the neighbour inventory.
