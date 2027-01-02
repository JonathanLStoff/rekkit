---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:gadgets-cursor-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: cursor: contract (writer B)

Write the contract from the Java: shape, facing, texture, stack size, durability, the creative tab, the recipe, the scenarios per attribute of planning/mods/openblocks.features.json for this item and the spec section cursor. Done: the file exists and make contract-check passes for cursor.

Size: ~40k tokens.
Covers: cursor
Read first: spec cursor
Files: planning/mods/openblocks.contract_b/cursor.json

## Comments

### 2026-12-30T00:43:57Z · @test-smith

[test-smith] done: Wrote planning/mods/openblocks.contract_b/cursor.json: sprite, max stack 1, no durability, OpenBlocks tab, use text and 9 scenarios covering all six cursor attributes (registration, store on block, activation from afar, distance limit, survival XP cost, creative free, container open through held cursor, 7-wool recipe with a red-wool negative). make contract-check names only 'openblocks:cursor: [missing -> content-author] in the contract, not in the port'.
Files: planning/mods/openblocks.contract_b/cursor.json
TESTS: 9 scenarios written (levels 1, 3 and 5). E2E: not run (no code of the mod exists; contract-check only). UNTESTED: 'use duration 50 ticks' (part of the L1 attribute): no step measures the use duration, so the attribute is covered by the registration scenario only; creative tab OpenBlocks: no step reads the creative tab, only the file's tab field; max stack 1: not read by a step, only by the contract's max_stack field; distance cut at 128 (port decision 4, no way to place a loaded block beyond 64 in a patch; setting 10 test covers the limit itself); same dimension: no step changes dimension; the stored side value is not pinned (the use step picks the clicked face and the harness does not say which), only its presence; exact absolute x, y, z are not pinned (the patch origin is absolute and unknown to me), but the activation scenario proves the stored position by toggling the lever there. Survival XP is set with experience set @s; the remaining XP after a successful activation is not read (reply format unknown). Assumptions to check against the harness: expect_block takes [x,y,z,regex]; ctl command reply format for item replace. Nothing was read from the other contract folder.

## Resolution

### 2026-12-30T00:43:57Z · @conductor

Wrote planning/mods/openblocks.contract_b/cursor.json: sprite, max stack 1, no durability, OpenBlocks tab, use text and 9 scenarios covering all six cursor attributes (registration, store on block, ac
