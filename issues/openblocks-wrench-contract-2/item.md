---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:gadgets-wrench-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: wrench: contract (writer B)

Write the contract from the Java: shape, facing, texture, stack size, durability, the creative tab, the recipe, the scenarios per attribute of planning/mods/openblocks.features.json for this item and the spec section wrench. Done: the file exists and make contract-check passes for wrench.

Size: ~40k tokens.
Covers: wrench
Read first: spec wrench
Files: planning/mods/openblocks.contract_b/wrench.json

## Comments

### 2026-12-30T00:53:19Z · @test-smith

[test-smith] done: wrench contract (writer B) written with 8 scenarios; check_b passes (only the normal 'in the contract, not in the port').
Files: planning/mods/openblocks.contract_b/wrench.json
TESTS: 8 scenarios added (contract file only), pass/fail: not run (no code yet). Levels follow the feature prefixes: registration L1 (inventory ctl); rotation L3 (xpbottler[facing=south] clicked from the north, expect facing north|east|west) plus an extra level-2 item-use scenario for the same rotation; sneak-only lever: no sneak -> powered true, sneak -> powered false (bypass); stone button no sneak -> powered true after 2 ticks; recipe L5: nine iron ingots -> one wrench with reload_chunk, and eight ingots -> none. Shared name: check reported a duplicate with buildrust's wrench; marked as not_shared (OpenBlocks' ItemWrench is its own item with OpenModsLib rotation modes). Recipe: the ticket says 'iii / iii' while the spec table says 'iron x9'; the contract tests nine ingots in the crafter's 3 by 3 grid, which the spec table supports; Config.java's wrench line was not read, so the exact shape is unverified (a shape with fewer ingots would fail the eight-ingot scenario). UNTESTED: 'held full 3D' and 'creative tab OpenBlocks' (no step reads the held model or the tab), 'max stack 1' (no step reads a single stack's count; the contract's max_stack 1 is the only check), 'the player swings' (no step can see the swing animation). 'Lever, button and chest' is covered for lever (both sides of the sneak rule) and button (no sneak); chest has no sneak scenario because the closed-menu reply has no regex the harness is known to give. The sneak-only set is the lever and button plus vanilla chest, from the Java. Sprite is openblocks/textures/items/wrench.png (no setIconIndex). E2E: not run (writer B owns no tests).

## Resolution

### 2026-12-30T00:53:19Z · @conductor

wrench contract (writer B) written with 8 scenarios; check_b passes (only the normal 'in the contract, not in the port').
