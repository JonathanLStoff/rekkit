---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:imaginary-block-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: imaginary block and item: contract (writer A)

Write planning contract file imaginary.json from the Java (BlockImaginary, ItemImaginary, TileEntityImaginary): block shape and states (shape, facing, view), no drops, hardness 0.3, sounds, the placement sound, the item's stack size 1, durability (none), the pencil and crayon forms, creative tab entries, and one scenario per attribute of the imaginary block and item in planning/mods/openblocks.features.json. Done: the file exists and make contract-check passes for imaginary.

Size: ~60k tokens.
Covers: imaginary
Read first: spec imaginary, imaginary_item
Files: planning/mods/openblocks.contract/imaginary.json

## Comments

### 2026-12-30T01:04:46Z · @test-smith

[test-smith] done: Writer A wrote planning/mods/openblocks.contract/imaginary.json: block (TESR only, full default shape, hardness 0.3, faces pencilBlock) and item (pencil/crayon sprites, max_stack 1, no durability); 6 block attributes and 6 item attributes, 15 scenarios; make contract-check names only 'in the contract, not in the port'.
Files: planning/mods/openblocks.contract/imaginary.json
TESTS: 0 Rust tests (contract only). E2E not run (no build, per brief). Parts no step can measure, or only partly: (1) hardness 0.3, the 'cloth' sound and the not-opaque flag: stated in the contract, no step reads break time, sound or opacity; a person listens for the sound. (2) View states (normal, solid_only, ghost) and the 21-state count: the views come from the imagination glasses (ItemImaginationGlasses.checkBlock, ItemCrayonGlasses), which this file does not cover; the scenarios test shapes and modes only, so that part is open for the glasses' contract. (3) Middle-click pick (clone_item_stack): no step pick: the drop scenario covers only 'no drops'. (4) Creative list of 17 items and the tooltip lines (Uses, Color, mode): no step reads the creative tab or tooltips. (5) Mobs passing through: only items are tested (a summoned item falls through a pencil block); no mob step. (6) Crafting remainder: the scenario mixes two crayons in a vanilla crafter over a chest (CrayonMixingRecipe: average Color 127,0,127 = 8323199, uses 2 x 0.9 = 1.8) and reads each input's remainder as 9.0 uses in crafter slot 0; the crafter putting remainders back into its slot is an assumption about the port's crafter, so a failure there may be the harness, not the port. (7) Bad data: the scenario checks only that a chat command still runs after a right click with Uses 'abc', Mode 99 and Color 'red'; the clamped values are not read back. (8) The inverted crayon and the normal crayon visibility scenarios depend on the player falling 3 blocks in 60 ticks; the thresholds (0.9 and 0.5) are the block tops (y 1 and 0). Glasses, view and visibility of a crayon while the player wears them: not in this file.

## Resolution

### 2026-12-30T01:04:46Z · @conductor

Writer A wrote planning/mods/openblocks.contract/imaginary.json: block (TESR only, full default shape, hardness 0.3, faces pencilBlock) and item (pencil/crayon sprites, max_stack 1, no durability); 6
