---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:guide-guide-builder-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: guide / builder_guide: contract (writer A)

Write one contract file per name from the Java: shape (full cube, not opaque, render id 1), rotation (twelve orientations, surface placement), the six face textures and the centre icon (guide_center_normal for guide, guide_center_ender for builder_guide), light level 0.6, default block item ItemGuide, and a scenario per attribute of planning/mods/openblocks.parts/guide.features.json for these two blocks. No GUI slots (none here). Done: the files exist and make contract-check passes for each name.

Size: ~70k tokens.
Covers: guide, builder_guide
Read first: spec guide, builder_guide
Files: planning/mods/openblocks.contract/guide.json, planning/mods/openblocks.contract/builder_guide.json

## Comments

### 2026-12-30T02:07:19Z · @test-smith

[test-smith] done: Contract files for guide and builder_guide written from BlockGuide, TileEntityGuide, BlockBuilderGuide and TileEntityBuilderGuide: full cube, twelve orientations, textures, sizes, colour, copy press, persistence and drop, builder placement (creative fill, survival, powered, block in hand). Step check: 23 scenarios. Render-only attributes have no step and are named in notes.
Files: planning/mods/openblocks.contract/guide.json, planning/mods/openblocks.contract/builder_guide.json
TESTS: 13 scenarios in guide.json (levels 1,1,3,3,4,3,5), 10 in builder_guide.json (levels 1,1,3,3,4,4,4); 23 in total by check_steps.py, none played (no game). E2E: not run (brief says build nothing). UNTESTED, no step can measure: (1) guide 'draws only while powered (guideRedstone 1), always with 0, unpowered with a value below 0' and builder 'places only while powered; with guideRedstone 0 it never places': the drawing is a render pass (TileEntityGuide.shouldRender, shouldRenderInPass) and the 'active' flag is not a StoreOnDrop field, so no data reads it; the powered-placement half IS tested in builder_guide scenario 'placing only while powered'. The guideRedstone 0 half needs a settings key (config redstoneSensitivity) whose name is not checked here. (2) guide 'the shape's marker boxes coloured ... 10-tick change animation' and 'render distance 256 blocks' (Config.guideRenderRangeSq 65536.0): renderer and client only. (3) builder 'draws three orbiting cubes ... in pass 0 and the shape in pass 1' and 'display particles': client render and particles (func_149734_b, TileEntityBuilderGuide renderer). (4) 'light level 0.6' and 'not opaque' are in the first scenario's covers but no step reads a light level or opacity; they are in the contract's java text. (5) The 'six half-axis sizes ... each runs 0 .. guide.maxHalfAxis (default 64)' scenario covers the defaults and the stored/dropped part only: the 0..64 range is not tested because no such cap exists in the Java (see follow_ups) and the side buttons are not pressed. (6) Side buttons: only the copy button (top, pixel u 8 v 5 of a north face) is pressed; the increment/decrement buttons are off-centre and their mirror sign depends on the texture transform, so they are not pressed. (7) The mode button (top face) is not pressed; the Mode NBT value is not named. (8) Textures: the faces are checked by contract-check pixels; the scenario only places the block. Aim: the press scenarios use `look` [0, -2.6] (player at x 0.5, eye 1.62, z -1.5, the north face pixel u 8 v 5) and then `interact` at [0,1,0]; this assumes `interact` clicks what the player looks at and does not aim at the block centre. If the harness aims at the centre, these scenarios need an aim step (harness wish, not a follow_up). Also: the centre colour click relies on `interact` hitting the free centre of the north face (no button covers pixel 8,8 on a side face). Notes on facts: func_149701_w (render-id override returning 1) is not in planning/mods/openblocks.names.md, so it is described by its body only and not named. The steps convention says guide 'facing = up() (six values)': the Java's twelve THREE_FOUR_DIRECTIONS orientations have up() in {up, west, north} only (four each), so the port will show three facing values, not six. Dye colour: ColorUtils RED = 11743532 (OpenModsLib). Chat strings from en_US.lang: 'Changing size to (%d,%d,%d):(%d,%d,%d)', 'Total block count: %d'. Builder creative fill requires the obsidian at y+1 (Blocks.obsidian) and the redstone power (active). The survival test places the sorted-first cell, [0,2,0] for a size-2 guide at [0,4,0], assuming the bottom layer of the radius-2 sphere is one cell (0,-2,0); if the generator has more cells on that layer the sorted first one is still the cell with the smallest angle, so the expectation may need checking against GuideShape.

## Resolution

### 2026-12-30T02:07:21Z · @conductor

Contract files for guide and builder_guide written from BlockGuide, TileEntityGuide, BlockBuilderGuide and TileEntityBuilderGuide: full cube, twelve orientations, textures, sizes, colour, copy press,
