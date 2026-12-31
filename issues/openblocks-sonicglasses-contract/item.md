---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:gadgets-sonicglasses-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: sonicglasses: contract (writer A)

Write the contract from the Java: shape, facing, texture, stack size, durability, the creative tab, the recipe, the scenarios per attribute of planning/mods/openblocks.features.json for this item and the spec section sonicglasses. Done: the file exists and make contract-check passes for sonicglasses.

Size: ~40k tokens.
Covers: sonicglasses
Read first: spec sonicglasses
Files: planning/mods/openblocks.contract/sonicglasses.json

## Comments

### 2026-12-30T00:44:16Z · @test-smith

[test-smith] partial: sonicglasses contract written with 3 scenarios (level 1 registration and worn armour, level 5 recipe with a negative); make contract-check still names 4 problems for openblocks:sonicglasses that no step in the harness can test yet.
Files: planning/mods/openblocks.contract/sonicglasses.json
TESTS: 3 scenarios added in the contract (not test code). E2E: not run (contract mode). Open contract-check problems for sonicglasses, none fixable by a scenario with the current steps: (1) level 2 item-use scenario needed (the item has durability 165): no step reads a worn armour stack's damage (the damage step measures health lost, not durability, so a scenario on it would pass for the wrong reason and was removed); (2) level 3 'worn helmet draws the glasses model with texture glasses.png': the first-person view draws no helmet and no step takes a third-person photo; the texture is only checkable by contract-check's pixel compare if the port's armour texture is named; (3) level 3 'loot into the dungeon chest when sonicGlassesLoot is on (weight 2)': the dungeon loot is random and no step places a dungeon chest; (4) level 4 'worn glasses drive the sound events (sound_events feature)': a separate ticket per the spec, and the harness has no sound. Also not covered: 'armour in the helmet slot only' (the negative of other slots is not played), and the armour texture path is in the 'use' text because the contract has no field for it. Recipe output count 1 and the stick, iron ingot, iron helmet and obsidian items are from the brief's table; the recipe call was not opened. Harness wish (not a follow_up): a step that reads a worn armour's durability, and a third-person photo. I did not open or look at the other writer's contract folder.

## Resolution

### 2026-12-30T00:47:19Z · @conductor

The file is written; the L2 attribute it missed is now in the outline and the steps page has the wear and loot steps. The settle ticket adds them.
