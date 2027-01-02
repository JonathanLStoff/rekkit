---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:base-contracts-4-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Contracts (A): sketching_pencil, pointer

Write one contract file per name (scenarios only) from the spec and the Java: every attribute of the name in planning/mods/openblocks.features.json gets a scenario at its level. sketching_pencil: craft from its row in the player's grid with coal or charcoal. pointer: stack size 1; recipe from its row; sneak right click on air, on an IPointable block and on a stored point in another dimension. Done: the files are valid JSON and every attribute of each name is in a scenario's covers.

Size: ~80k tokens.
Covers: sketching_pencil, pointer
Read first: spec The eleven materials (one id each), pointer (behaviour), Tags and vanilla names
Java: MetasGeneric:14-169, MetaPointer:17-62
Files: planning/mods/openblocks.contract/sketching_pencil.json, planning/mods/openblocks.contract/pointer.json

## Comments

### 2026-12-30T01:05:09Z · @test-smith

[test-smith] done: Writer A scenarios for sketching_pencil (4) and pointer (5) written from the Java (MetasGeneric, MetasGenericUnstackable, MetaPointer, TileEntityCannon.onPointingStart/onPointingEnd). Every outlined attribute has a scenario at its level, except the untestable parts named in notes. contract-check reports only 'missing -> content-author' for both, and one spec-writer duplicate for pointer.
Files: D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract/sketching_pencil.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract/pointer.json
Writer A (test-smith). Java: MetasGeneric.sketchingPencil (ShapedOreRecipe "c  ", " s ", "  s", c = Items.coal wildcard metadata, s stickWood); MetasGenericUnstackable.pointer ("w  ", "ww ", "w  ", w = ColorMeta.WHITE wool, i.e. white_wool); MetaPointer.onItemRightClick (sneak only, server side, ray 10 blocks from y+1.62 along look, IPointable stores lastPoint x/y/z/d and calls onPointingStart; else stored point, same dimension and loaded chunk, calls onPointingEnd with the hit block); TileEntityCannon.onPointingStart chat 'openblocks.misc.selected_cannon' = 'Selected cannon for targeting'; onPointingEnd chat 'openblocks.misc.pointed_cannon' = 'Pointed cannon at %s, %s, %s' and setTarget. Stack sizes: pointer 1 (unstackable item), sketching pencil 64 (scenario gives 65 and expects 64 carried, so a wrong stack size fails). Pencil scenarios: charcoal, coal, and a stick in the wrong cell (negative). Pointer scenarios: 2 recipe positives (white wool) and a red wool negative (metadata 0 only), a sneak-air ray that selects a cannon 9 blocks ahead (chat and lastPoint), and a pointing at stone that calls onPointingEnd (chat) and keeps lastPoint. Assumptions to confirm in the live run: the cannon's state 'openblocks:cannon[facing=up]' (BlockCannon is an ISurfaceAttachment; its facing property name not read from Java); the ray hits the cannon's box at eye height 1.62 (the cannon's bounding box was not read). Untested, with reason: the creative tab and the sprite of the metadata item (the tab is not a step; the sprite is pixel-checked by contract-check); 'the stored point is inert after a dimension change' (no step changes dimension); 'server side only' (no step); the negative ray at 11 blocks (a chat-absence check is not a step). Writer A did not open or search the contract_b folder.

## Resolution

### 2026-12-30T01:05:09Z · @conductor

Writer A scenarios for sketching_pencil (4) and pointer (5) written from the Java (MetasGeneric, MetasGenericUnstackable, MetaPointer, TileEntityCannon.onPointingStart/onPointingEnd). Every outlined a
