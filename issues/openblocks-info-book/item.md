---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:gadgets-info_book-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: info_book: contract (writer A)

Write the contract from the Java: shape, facing, texture, stack size, durability, the creative tab, the recipe, the scenarios per attribute of planning/mods/openblocks.features.json for this item and the spec section info_book. Done: the file exists and make contract-check passes for info_book.

Size: ~40k tokens.
Covers: info_book
Read first: spec info_book
Files: planning/mods/openblocks.contract/info_book.json

## Comments

### 2026-12-30T00:44:06Z · @test-smith

[test-smith] done: info_book contract written: 8 scenarios over the 5 outlined attributes (levels 1, 2, 3, 4, 5); make contract-check shows only the normal 'in the contract, not in the port' line for openblocks:info_book.
Files: planning/mods/openblocks.contract/info_book.json
TESTS: 8 scenarios added in the contract (not test code). E2E: not run (contract mode). UNTESTED: (1) first join grant: the session's player has already joined and no step clears the OpenBlocks givenManual tag, so only 'not given again after a relog' is played (covers the 'once' half). (2) Page contents after the intro: no step turns pages or clicks the book's buttons; the screen-open scenarios check the book's first screen by a photo change only. (3) Client-only rule: the harness plays on the client, nothing to check. (4) Recipe output count 1 is assumed from a shapeless recipe; the recipe registration call was not opened. (5) 'texture info_book' is checked by the sprite field (single 16x16 file openblocks/textures/items/info_book.png). Harness wish (not a follow_up): a step that resets a player's OpenBlocks persistent tag (givenManual) would let the first-join grant be played. I did not open or look at the other writer's contract folder.

## Resolution

### 2026-12-30T00:44:07Z · @conductor

info_book contract written: 8 scenarios over the 5 outlined attributes (levels 1, 2, 3, 4, 5); make contract-check shows only the normal 'in the contract, not in the port' line for openblocks:info_boo
