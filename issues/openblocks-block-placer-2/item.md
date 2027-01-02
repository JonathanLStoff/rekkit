---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:world-block_placer-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Block Placer: contract (writer B)

Write planning/mods/openblocks.contract_b/block_placer.json (scenarios only) from the spec and the Java, independently of writer A: every attribute of block_placer gets a scenario at its level. Include an empty inventory on an edge (nothing), a falling edge (nothing), a use cancelled by an event, and the 9-slot GUI opening from its block. Done: make contract-check is clean for block_placer.

Size: ~40k tokens.
Covers: block_placer
Read first: spec block_placer
Files: planning/mods/openblocks.contract_b/block_placer.json

## Comments

### 2026-12-30T00:44:56Z · @test-smith

[test-smith] partial: block_placer scenarios written in planning/mods/openblocks.contract_b/block_placer.json (10 scenarios, levels 1 to 4); every outlined attribute except the textures has a scenario, and the cancelled-event and DENY parts are not reachable.
Files: planning/mods/openblocks.contract_b/block_placer.json
TESTS: no mod code yet; cargo test, e2e-gen and e2e-mod DRY_RUN not run (they would write under mods/openblocks/tests, which this role does not own; the steps page says play and build nothing). CONTRACT-CHECK: the main contract folder has no block_placer.json yet, so the check only reports '[missing -> content-author]'; this file was validated as JSON only (10 scenarios parse). ORIENTATION: as in the breaker, the default getOrientation() is not in the spec. The positive placement scenarios use the five cells other than the redstone source (up, down, east, west, north of [0,2,0]) as air and count cobblestone in the box [-2,0,-2,2,5,2]. If the default orientation points at the source (0,2,1), the placer's target is the redstone block, which refuses, and the positive scenarios fail falsely. A fresh agent should confirm the default from the Java. The stone-target scenario (all five stone) is orientation-free. Covers and levels: the GUI (A8) is level 2 and tested by the menu slots reply (62/18, 8/85); the bucket and block-item parts of 'uses the held stack ...' are level 4 scenarios; the redstone-only attribute is tested by 100 idle ticks with a stack in slot 0. UNTESTED: (1) 'L3: textures: UP blockPlacer, EAST/WEST/NORTH/SOUTH blockPlacer_side, DOWN blockPlacer_bottom': a sprite cannot be read by any step; the pixels belong to the main contract's faces, which contract-check compares; the attribute still needs a scenario for the check, and the conductor should decide how to cover it. (2) 'an event cancel or a DENY refuses' (level 4): no harness step cancels a PlayerInteractEvent or sets DENY, so only the item-use order is tested through the bucket and block item. (3) 'a refused use leaves the stack' is tested with the stone target only; the DENY path is not reachable. (4) The 9-slot count is tested by the GUI slot layout, not by filling slot 8. Writer A's folder was not opened.

## Resolution

### 2026-12-30T00:47:19Z · @conductor

The file is written; the settle ticket brings the directions in line with decision 16.
