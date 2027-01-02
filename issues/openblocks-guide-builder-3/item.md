---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:guide-guide-builder-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: guide / builder_guide: contract (writer B)

Write one contract file per name from the Java: shape (full cube, not opaque, render id 1), rotation (twelve orientations, surface placement), the six face textures and the centre icon (guide_center_normal for guide, guide_center_ender for builder_guide), light level 0.6, default block item ItemGuide, and a scenario per attribute of planning/mods/openblocks.parts/guide.features.json for these two blocks. No GUI slots (none here). Done: the files exist and make contract-check passes for each name.

Size: ~70k tokens.
Covers: guide, builder_guide
Read first: spec guide, builder_guide
Files: planning/mods/openblocks.contract_b/guide.json, planning/mods/openblocks.contract_b/builder_guide.json

## Comments

### 2026-12-30T02:07:23Z · @test-smith

[test-smith] done: Writer B contract files for guide (10 scenarios) and builder_guide (8 scenarios) written from the Java; check_b clean except the attributes no step can measure (listed in notes); check_steps prints only the scenario count.
Files: planning/mods/openblocks.contract_b/guide.json, planning/mods/openblocks.contract_b/builder_guide.json
Result fields. TESTS: not applicable (contract files, no Rust tests). E2E: not run (no build, no game, per the brief). UNTESTED (attributes with no step that can measure them): (1) guide L4 'a click on a face button changes one half axis ... a chat line reports the sizes and the cell count': the steps have no hit point for a click on a sub-region of a face (click_at is for screens only); the Java is BlockGuide.java:85-131 (side buttons) and 114-127 (top/bottom), TileEntityGuide.java:191-227, 383-387, 373-381 (chat keys openblocks.misc.change_box_size and total_blocks). Needs a harness step for a hit point on a block face, or a ctl command that calls the TE's size and mode methods. (2) builder_guide L3 'display particles: smoke at y + 0.8, cyan flame at y + 0.7': particles are not visible to any step; Java BlockBuilderGuide.java:29-34. (3) builder_guide L3 orbiting cubes: only the shape in pass 1 is measured (photo diff against an unpowered guide); the three orbit cubes in pass 0 have no baseline a photo could separate from the block itself. (4) builder_guide L4 'cells not loaded are skipped' and the survival 'first loaded air cell in sorted order' order and the placement trail: order and loading cannot be set up in a plot, and the trail is a particle. The survival scenario checks one placement and one item. (5) guide L1 'not opaque, normal cube render, light level 0.6': no step reads light level or opacity; Java BlockGuide.java:141 (setLightLevel 0.6, light 9), 146-152 (isOpaqueCube false, renderAsNormalBlock true). (6) guide L3 'twelve orientations': the scenario sets facing and turn as steps.md names them (six facings, turn 0 to 3); the Java enum BlockRotationMode THREE_FOUR_DIRECTIONS (lines 259-325) lists twelve entries, so the port may name the states differently. Check the builder's state names when the port exists. (7) guide L3 'each runs 0 .. guide.maxHalfAxis (default 64)': the cap is not in TileEntityGuide (incrementHalfAxis, lines 191-196, has no upper bound and decrement stops at 0); the 64 may be enforced elsewhere (not found in this class). The 0 floor is in the Java; the 64 is not tested. (8) guide L3 'the shape is ... sorted and turned by the orientation' and 'never stored': the shape cell count and turn are not readable except by a click (see 1) or by the builder's placement, which the builder scenarios use with sizes 1 and 2; the photo test covers that the shape follows the sizes. (9) guide L3 'the shape's marker boxes ... 10-tick change animation': the colour is measured by a photo diff; the 10-tick animation and the translucent pass are not. (10) guide L3 'render distance 256': measured by setting guide.renderDistanceSq to 1.0 and a photo diff (the TE's render distance, TileEntityGuide.java:351-354). The 256 default itself is not compared. Other notes: Mode is an int (the GuideShape ordinal, ItemGuide.java:56-63), so the guide's Mode is written as 2 (Cuboid), not by name. The dye is minecraft:red_dye with rgb 11743532 (OpenModsLib ColorUtils ColorMeta.RED). Photo thresholds (min_changed 200, min_colors 16) are my choice, not Java numbers: the harness owner may tune them. The interact step is assumed to hit the middle of the block: on the four sides the centre 6..10 x 6..10 texture area has no button (BlockGuide.java:92-103), so the dye and the builder placement work there; a top or bottom hit could land on a mode button, which is why the builder scenarios place with a held ItemBlock (buttons are inactive then, BlockBuilderGuide.java:22-25). Several Mode and sizes writes use data merge with the original's names (PosX, NegX, Color, Mode). The sphere shell counts were computed from OpenModsLib GeometryUtils.makeEllipsoid (lines 49-91) with a script: 18 cells for radius 1, 54 for radius 2, 690 for radius 8 (the default); the builder's shape with the centre left out is 0 for radius 1 and 54 for radius 2. check_steps printed 31 for these two names; my files hold 10 and 8 (18), so the other 13 most likely come from same-named files in the other folder, which I did not open. Check it if the number matters. I saw no file of the other writer's folder; check_b only reported about this folder's files (plus the usual 'in the contract, not in the port').

## Resolution

### 2026-12-30T02:07:24Z · @conductor

Writer B contract files for guide (10 scenarios) and builder_guide (8 scenarios) written from the Java; check_b clean except the attributes no step can measure (listed in notes); check_steps prints on
