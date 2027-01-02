---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:world-item_dropper-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Item Dropper: contract (writer B)

Write planning/mods/openblocks.contract_b/item_dropper.json (scenarios only) from the spec and the Java, independently of writer A: every attribute of item_dropper gets a scenario at its level. Include the 9-slot GUI, the hopper recipe, and that the drop never leaves a second item for one edge. Done: make contract-check is clean for item_dropper.

Size: ~40k tokens.
Covers: item_dropper
Read first: spec item_dropper
Files: planning/mods/openblocks.contract_b/item_dropper.json

## Comments

### 2026-12-30T00:45:00Z · @test-smith

[test-smith] partial: item_dropper scenarios written in planning/mods/openblocks.contract_b/item_dropper.json (7 scenarios, levels 1 to 3): registration, the hopper recipe, the 9-slot GUI, one item per rising edge with the rest kept, an empty dropper, no drop over 100 idle ticks, and a hopper that cannot push in.
Files: planning/mods/openblocks.contract_b/item_dropper.json
TESTS: no mod code yet; cargo test, e2e-gen and e2e-mod DRY_RUN not run (they would write under mods/openblocks/tests, which this role does not own; the steps page says play and build nothing). CONTRACT-CHECK: the main contract folder has no item_dropper.json yet, so the check only reports '[missing -> content-author]'; the file was validated as JSON only (7 scenarios parse). The dropper's drop direction is fixed (DOWN) by the Java, so no orientation is needed here, unlike the breaker and placer. 'The drop never leaves a second item for one edge': tested as 1 item on the ground and 2 left in the slot after one rising edge, with 40 ticks of waiting. Level choices: the hopper scenario is level 3 because the attribute is L3 (no side config); it is a pipe check, which the spec's level table would file under level 6, so the conductor may want it moved. UNTESTED: (1) 'L3: textures: DOWN itemDropper_down; the other faces: not checked': a sprite cannot be read by any step; the pixels belong to the main contract's faces; the attribute still needs a scenario for the check, and the conductor should decide how to cover it. (2) 'the item is dropped one block below the dropper ... with zero motion; the eye offset of the drop: not checked': the scenario checks that one item is within radius 3 and that it is cobblestone, but not that it lies one block below, because the spec leaves the eye offset open and no step reads an item's exact position. (3) 'no energy, no fluid': nothing to measure; only the no-pipe part is tested. The 'ctl command execute if entity' reply is matched on the word cobblestone; the exact shape of that reply is unverified until contract-check reads this folder. Writer A's folder was not opened.

## Resolution

### 2026-12-30T00:47:19Z · @conductor

The file is written; no direction (NONE), the settle ticket checks the drop position.
