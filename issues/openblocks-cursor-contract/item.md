---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:gadgets-cursor-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: cursor: contract (writer A)

Write the contract from the Java: shape, facing, texture, stack size, durability, the creative tab, the recipe, the scenarios per attribute of planning/mods/openblocks.features.json for this item and the spec section cursor. Done: the file exists and make contract-check passes for cursor.

Size: ~40k tokens.
Covers: cursor
Read first: spec cursor
Files: planning/mods/openblocks.contract/cursor.json

## Comments

### 2026-12-30T00:44:00Z · @test-smith

[test-smith] done: cursor contract written: 12 scenarios over the 6 outlined attributes (levels 1, 2, 3, 5), make contract-check shows only the normal 'in the contract, not in the port' line for openblocks:cursor.
Files: planning/mods/openblocks.contract/cursor.json
TESTS: 12 scenarios added in the contract (not test code). E2E: not run (contract mode; no code of the mod exists). UNTESTED: (1) 'use duration 50 ticks' and the creative tab placement in 'registered, creative tab OpenBlocks, use duration 50 ticks': no step measures a use time or a tab; the registration part is covered by 'cursor is registered and given'. (2) 'same dimension' in the right-click-in-air attribute: no second dimension is played. (3) 'when it is loaded': not played, the lever's chunk is loaded by the player's trip. (4) 'while held, containers open through the cursor': the scenario proves a held cursor lets a chest open, but the harness has no denier, so vanilla passes it too; the ALLOW event itself is not isolated. Survival XP cost checked as the total (levels^2+6*levels+points, valid up to level 16) dropping by 15 to 16; the exact cost depends on the player's feet position (distance from the feet to the block corner, as the Java does). The tp back uses [0,0,-2] (the harness adds 0.5; -1.5 is flagged as an edge). Sneaking is used around every cursor use on a lever so the lever is not toggled by the right-click itself (Java: sneaking skips onBlockActivated on use). The distance-cut test (setting 200, lever at 125 accepted, lever at 130 refused) follows decision 4 (cut at 128), not the Java, which has no cut; settings key gadgets.cursorDistanceLimit from base.md. I did not open or look at the other writer's contract folder.

## Resolution

### 2026-12-30T00:44:00Z · @conductor

cursor contract written: 12 scenarios over the 6 outlined attributes (levels 1, 2, 3, 5), make contract-check shows only the normal 'in the contract, not in the port' line for openblocks:cursor.
