---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:world-item_dropper-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Item Dropper: contract (writer A)

Write planning/mods/openblocks.contract/item_dropper.json (scenarios only) from the spec and the Java: every attribute of item_dropper gets a scenario at its level. Include one item per rising edge from the first non-empty slot, the drop one block below with zero motion, an empty inventory doing nothing, and no per-tick action. Done: make contract-check is clean for item_dropper.

Size: ~40k tokens.
Covers: item_dropper
Read first: spec item_dropper
Files: planning/mods/openblocks.contract/item_dropper.json

## Comments

### 2026-12-30T00:48:04Z · @test-smith

[test-smith] done: item_dropper contract written: facts (full, facing none, faces all/bottom, 9-slot GUI 176x167) and 9 scenarios covering all 8 item_dropper outline attributes; make contract-check reports only 'missing -> content-author' (no port yet).
Files: planning/mods/openblocks.contract/item_dropper.json
STATUS: done. TESTS: 0 cargo tests (contract mode; no mod code owned). Scenarios: 9 (levels 1, 2, 3). contract-check for item_dropper: clean apart from 'missing -> content-author'. E2E: not run (contract mode). Java read: BlockItemDropper uses BlockRotationMode.NONE, so no facing (facing 'none'); only DOWN texture is set in the class, the other faces use the OpenBlock default: the contract names all faces as itemDropper.png and bottom as itemDropper_down.png, which is an assumption about the default icon (not read: OpenBlock#func_149651_a is not in OpenModsLib under that name); a person should confirm the default sprite. TileEntityItemDropper: setRedstoneSignal acts on change to true with a non-empty inventory; dropItem() splits one from the first non-empty slot and calls dropItemAt(stack, x, y, z, DOWN). Scenarios check the drop by 'execute positioned {x} {y} {z} if entity @e[type=item,distance=..1.5]' (the cell below; a drop at the dropper's own level is 1.97 away and fails) with expect 'Test passed', motion by data Motion[0] and Motion[2] (both under 0.01), and Pos[1] < 1. The 'Test passed' / 'Test failed|No entity was found' texts of execute if entity are assumed from the steps doc: check them on the first run. Hopper scenario: a hopper above the dropper must keep its stone (the dropper does not take pipe input, per the outline's claim); if the port lets a hopper in, the hopper empties and the scenario fails. Not testable: (1) 'no energy, no fluid': no step reads an energy or fluid store for a block without one; the hopper scenario covers the side part; (2) 'the eye offset of the drop: not checked' (stated in the outline, not tested); (3) 'the drop's cancelled event logs and drops nothing': no event hook, so not played; (4) the creative tab: not a step; (5) textures: the photo scenario (look -10 from below, dropper at [0,2,0]) proves the bottom face is drawn (min_colors 8, no magenta), not the exact sprite; the pixel check of faces does that via contract-check; (6) the GUI slot layout is checked by the harness from the gui facts; 'menu slots' only proves the screen is open; (7) L5 persistence is not an outline attribute of this block: no reload_chunk scenario was written, although the test-levels table asks for one on a block with a GUI. Registry id: contract uses 'openblocks:item_dropper' (the outline id); the Java lang key is tile.openblocks.itemDropper.name, so the port's registry name should be checked against the outline id.

## Resolution

### 2026-12-30T00:48:05Z · @conductor

item_dropper contract written: facts (full, facing none, faces all/bottom, 9-slot GUI 176x167) and 9 scenarios covering all 8 item_dropper outline attributes; make contract-check reports only 'missing
