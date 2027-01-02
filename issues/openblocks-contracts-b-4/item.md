---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:base-contracts-4-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Contracts (B): sketching_pencil, pointer, second set

Write one contract file per name (scenarios only) from the spec and the Java: every attribute of the name in planning/mods/openblocks.features.json gets a scenario at its level. sketching_pencil: the coal ingredient takes either coal or charcoal, and a wrong ingredient fails the craft. pointer: the stored point survives a relog, a dimension change makes it inert, and a stored point in an unloaded chunk does nothing. Stack size 1 and the creative tab listing. Done: the files are valid JSON and every attribute of each name is in a scenario's covers.

Size: ~80k tokens.
Covers: sketching_pencil, pointer
Read first: spec The eleven materials (one id each), pointer (behaviour), Tags and vanilla names
Java: MetasGeneric:14-169, MetaPointer:17-62
Files: planning/mods/openblocks.contract_b/sketching_pencil.json, planning/mods/openblocks.contract_b/pointer.json

## Comments

### 2026-12-30T01:06:23Z · @test-smith

[test-smith] partial: Writer B contracts for sketching_pencil (4 scenarios) and pointer (7 scenarios) written and valid JSON. check_b: only 'in the contract, not in the port' lines, plus one name clash for pointer that the conductor must decide.
Files: planning/mods/openblocks.contract_b/sketching_pencil.json, planning/mods/openblocks.contract_b/pointer.json
sketching_pencil: Java MetasGeneric.java:124-131 (recipe "c  ", " s ", "  s", c = any coal metadata, s = stickWood). Covers: max stack 64 (level 1, give 65 -> 64 + 1), the recipe with coal, charcoal and a wrong ingredient (level 4). pointer: MetasGenericUnstackable.java:16 (recipe "w  ", "ww ", "w  ", white wool), MetaPointer.java:17-62, TileEntityCannon.onPointingStart/onPointingEnd/setTarget (chat openblocks.misc.selected_cannon = 'Selected cannon for targeting', pointed_cannon = 'Pointed cannon at %s, %s, %s'). Cannon block: BlockCannon box 0.3-0.6 x 0-0.7 x 0.3-0.7 at cell (0,1,8), support stone under it; ray from the eye at pitch 0 hits it at 9.8 blocks. Level 2 item-use scenario for pointer has no covers (the rule needs one for an item with a use). Not testable, named here: 'a dimension change makes it inert' (the plot cannot change dimension); 'a stored point in an unloaded chunk does nothing' (no step unloads a chunk away from the player; reload_chunk drops and reloads it at once); 'server side only'; the pencil's sprite and the pointer's sprite are not compared by any step (the files are openblocks/textures/items/sketching_pencil.png and pointer.png); 'creative tab tabOpenBlocks' is not checkable by a step. The relog scenario assumes the pointer is still the selected hotbar item after the relog step; if the harness does not keep the selection, the scenario fails for that reason, not the port. Scenarios use ctl command 'item replace block' with crafter container slots, as the steps doc does.

## Resolution

### 2026-12-30T01:06:44Z · @conductor

Both files complete; the open name question is decided (not shared, reason in writer A's file, the third reader copies it).
