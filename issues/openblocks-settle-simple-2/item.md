---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- mod:openblocks
- step:2
- role:test-smith
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: settle contracts: path, ropeladder

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 9 to 17 in planning/mods/openblocks.groups.md win.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: path, ropeladder
Files: planning/mods/openblocks.contract/path.json, planning/mods/openblocks.contract_b/path.json, planning/mods/openblocks.contract/ropeladder.json, planning/mods/openblocks.contract_b/ropeladder.json

## Comments

### 2026-12-30T01:22:08Z · @test-smith

[test-smith] done: path and ropeladder settled in both writer folders from the Java; facts identical in both files, scenarios split so each is proven once; no compare DIFFERS left for these names; check_b and contract-check name no placeholder or broken step for them.
Files: planning/mods/openblocks.contract/path.json, planning/mods/openblocks.contract_b/path.json, planning/mods/openblocks.contract/ropeladder.json, planning/mods/openblocks.contract_b/ropeladder.json
TESTS: 0 Rust tests added (no crate code touched). cargo test and make e2e-gen / e2e-mod DRY_RUN were NOT run: the conductor said build nothing and run no e2e target. E2E: not run.

CHECKS: make contract-compare names no DIFFERS for path or ropeladder; only 'only A tests / only B tests' notes remain (the split is intended). contract-check (writer A) and py -3 target/fleet/check_b.py path ropeladder name no placeholder and no broken step for these names; the remaining 'no scenario' lines are attributes the other folder covers, or the untested list below.

PATH (both files; facts identical):
- faces: 'assets/openblocks/textures/blocks/path.png#0' (B) -> 'openblocks/textures/blocks/path.png' (steps page, texture rule).
- hardness 1.0 and sound stone: BlockPath.java:11-15 ctor sets neither; decision 13 gives OpenBlock's values. Kept as hardness key; sound moved into java text (no sound key).
- collision none: BlockPath.java:21-23 (func_149668_a returns null). Moved into java text (not a schema key).
- opaque false: BlockPath.java:17-19 (func_149662_c false). Moved into java text.
- shape stays [0,0,0,16,1.6,16]: BlockPath.java:14 func_149676_a(0,0,0,1,0.1,1) = 0.1 block = 1.6 px (matches both).
- render/drawing facts (A 'render', B 'drawing'): neither key is in the schema; the same facts now sit in java text: BlockPathRenderer.java:22-63 (seed, width/length nextDouble*0.3+0.1, x/z nextDouble*(1-w), overlap test on x-z rectangle, top 0.05*nextDouble+0.02).
- shape_note removed (not a schema key; its content is in java text).
- placement: BlockPath.java:25-32 (canPlaceBlockAt needs side-solid top of the block below). A's torch scenario was wrong: the path went into the cell in front of the torch, whose floor is solid, so it did not test the rule; B's torch scenario had the same flaw. Replaced by a hole test (the cell below is air): expects air, and a stone top that accepts the path.
- neighbour break: BlockPath.java:34-39 drops via func_149697_b and removes itself: the drop lands on the ground, so expect_entity (B), not expect_item (A, which counts the player's inventory).
- A's walk scenario used key 'w' and 'z_0'/'z_1' names; changed to steps-page form ('forward', 'position.2', '> 1.5').
- 'procedural render ... the engine hook is a gap' covers text (A) is not a features attribute: removed from covers; the drawing attribute is covered by the field scenario.
- covers texts updated to features.json without the L-prefix. Both writers' 'L1:'/'L3:' prefixes removed.
- 'use' text added (one identical text in both files): right-click a block's face places it in the cell in front of that face, only where the block below is side-solid.

ROPELADDER (both files; facts identical):
- faces: texture path without assets/ and #0 (rule).
- group, geometry, render-like keys removed (not schema keys; the facts sit in java text). Shape [0,0,0,16,16,0.25]: the 1/64 quad on the north plane (BlockRopeLadder.java:81-91 getBlockBounds with 0.015625; RENDER_THICKNESS at line 29).
- hardness 0.4: BlockRopeLadder.java:34 (func_149711_c). sound: Block.soundTypeLadder (line 35), moved to java text.
- drops: func_149745_a (line 49-51) 1, or 0 in infinite mode (setting ladder.infiniteMode, from planning/mods/openblocks.parts/base.md line 145).
- neighbour update: BlockRopeLadder.java:97-103 calls world.func_147468_f only, no drop. B's old scenario expected an item on the ground: corrected to expect_entity ==0. Keep scenario: a rope above the one whose wall is removed stays (the 'above is not a rope' branch) and the break scenario are separate scenarios (they prove different branches).
- chain break: BlockRopeLadder.java:105-113 'if (--y > 0)': the Java stops at y 1 and leaves the rope at y 0. Decision 9 wins: the port goes down to one cell above the world's lowest cell, so y 0 is chained too. The scenario expects y 0 removed (four ropes, top broken). Decision 9 differs from the Java here, on purpose.
- column: BlockRopeLadder.java:132-146 'if (y <= 0 || ...) return' so the Java never places at y 0. Decision 9 wins: the port places at y 0 when the cell is air. Survival non-infinite with 3 in hand: 2 ropes (y 1, 2), 1 left (same as the Java: the stack stops it). Infinite from a wall at y 5: six ropes (y 0 to 5), stops above the stone at y -1 (Java would give five).
- collision: BlockRopeLadder.java:57-68 (a living entity collides only when get2dOrientation equals north(); others always). Walker scenario: from the front the walker stops at z about 0.36 (below 0.6); from the back it passes (above 1.5); the wall scenario from the earlier draft was removed because a stone wall would also stop the walker, so it could not tell the slab from the wall.
- climbing: isLadder BlockRopeLadder.java:45-47 (always true). Front climb: the walker stops inside the rope cell, then jump climbs. Back climb: teleported into the rope cell, then jump.
- placement on four sides: default state is facing=south (XP_YP, meta 0, steps page). Tests: a wall's south face gives facing=south; a wall's north face gives facing=north. East and west faces are not tested (two of four).
- thin quad: a photo diff from a bare wall (min_changed 200) proves it draws; the 1/64 thickness and 'not a cube' are not measured by any step.
- old 'look: north/south' and 'state: pos_z' forms changed to the steps page ([yaw, pitch], 'position.N'); 'action: down/up' changed to 'seconds'.
- old 'command: setblock ... destroy' used for breaks replaced by the 'break' step (survival where a drop is checked).

UNTESTED (attribute text in covers of no scenario, reason):
- path 'not opaque': no step reads opacity; BlockPath.java:17-19 (func_149662_c false).
- path 'no collision (entities walk through), thin selection box 0.1 tall': the walk proves the collision part; the selection box is not read by any step (shape in the contract). Counted covered by the walk.
- ropeladder 'collision slab ... non-living always': no step spawns a non-living entity that walks into the rope (Java: func_149743_a line 65-66).
- ropeladder 'flat double-sided quad render ... (not a cube)': the photo diff proves it draws; the thickness and the not-a-cube part are not measured.
- ropeladder 'registered, placeable on a surface in four directions': north and south walls only (east and west not tested); counted covered by the two tested directions.
- ropeladder 'stops at the world bottom and at the depth bound': the flat plot's floor stone at dy -1 stops the column first; the world's bottom is not reached without a long fill, and there is no depth bound in the Java (see follow_up). The infinite scenario covers the stop above the first solid cell.
- ropeladder 'breaking drops the rope below ... (depth capped)': the chain part is covered; the cap is not (no cap in the Java: decision 9).

## Resolution

### 2026-12-30T01:22:09Z · @conductor

path and ropeladder settled in both writer folders from the Java; facts identical in both files, scenarios split so each is proven once; no compare DIFFERS left for these names; check_b and contract-c
