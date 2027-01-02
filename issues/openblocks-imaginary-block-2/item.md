---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:imaginary-block-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: imaginary block and item: contract (writer B)

Write planning contract file imaginary.json from the Java (BlockImaginary, ItemImaginary, TileEntityImaginary): block shape and states (shape, facing, view), no drops, hardness 0.3, sounds, the placement sound, the item's stack size 1, durability (none), the pencil and crayon forms, creative tab entries, and one scenario per attribute of the imaginary block and item in planning/mods/openblocks.features.json. Done: the file exists and make contract-check passes for imaginary.

Size: ~60k tokens.
Covers: imaginary
Read first: spec imaginary, imaginary_item
Files: planning/mods/openblocks.contract_b/imaginary.json

## Comments

### 2026-12-30T01:03:04Z · @test-smith

[test-smith] done: Writer B contract for imaginary (BlockImaginary + ItemImaginary, one file): full-cube shape, horizontal facing, pencil block sprite, item sprites, max_stack 1, no durability, 17 scenarios over the block and item attributes; check_b reports only the two 'missing' lines that are normal for a contract without a port, and nothing about a scenario.
Files: D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract_b/imaginary.json
TESTS: 17 scenarios (levels 1, 3, 4, 5). E2E: not run (no code, per brief). Checked from the Java: BlockImaginary (hardness 0.3, cloth sound, TESR only, not opaque, no drops, suppressPickBlock, the TILE shape methods returning null/empty), ItemImaginary (ctor: max stack 1, maxDamage 0; Uses/Mode/Color; placement cost check and stack size 0 at 0 uses; creative mode change via sneak in air with the chat key; getContainerItem uses-1 or null; the four item passes and icons; name keys; tooltip keys; creative list). Lang texts from en_US.lang: 'Placement mode: %s', 'Panel', 'Magic Crayon', 'Magic Pencil'. TileEntityImaginary and its visibility rule were NOT read in the Java (budget): the solid column of the visibility table and walk-through come from the spec's table (imaginary_visibility_rule); the scenarios that depend on it (pencil stops a player, blue crayon falls through, red-matching crayon glasses make it solid) should be checked against TileEntityImaginary when the builder reads it. UNTESTED (no step reads it): hardness 0.3, cloth sound, place sound openblocks:crayon.place, not opaque, TESR only (no block model): the harness checks the model; middle-click pick (clone_item_stack, creative only); the creative list of 17 items and the creative tab; the stack size 1 and no durability bar (in the contract fields, not a scenario); the visible and selectable columns of the visibility table (client-only, no step); the 'mobs and items pass through' part (no mob or item scenario yet); the ghost and solid_only views (client-only); the bad Color data (only bad Uses text and Mode 9 are tested); the half-panel outline; stairs facing only south is tested (the other three yaws are not). Assumptions for the builder: item NBT as custom_data with Uses as float (10.0f), Mode as byte (0b to 7b), Color as int; a crayon is the item with Color (not damage 1 by itself); the block state names shape, view and facing, and block entity fields IsInverted, Type, Color (the original NBT names); expect_data and expect_block take [x,y,z,regex]; ctl inventory replies show Uses, Mode, and tooltip or display name text; the crafter remainder appears in the crafter's container at [0,1,0]. Block faces: 'all' is the pencil block sprite; the crayon uses openblocks/textures/blocks/crayonBlock.png (tinted by Color, drawn by the TESR) and the panel and half-panel sprites (pencilPanel, crayonPanel, pencilHalfPanel, crayonHalfPanel) are the TESR's per-shape sprites; the contract has one faces slot, so only the pencil block is named there. Item overlay passes (overlay_block and the seven others, GUI only in the world as blank) are noted in the item's use text, not as sprites. Item 'name' is 'Magic Pencil / Magic Crayon' (the two lang names). The 'missing' lines from check_b are 'in the contract, not in the port' (normal).

## Resolution

### 2026-12-30T01:03:04Z · @conductor

Writer B contract for imaginary (BlockImaginary + ItemImaginary, one file): full-cube shape, horizontal facing, pencil block sprite, item sprites, max_stack 1, no durability, 17 scenarios over the blo
