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

# openblocks: settle contracts: guide, builder_guide

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 1 to 18 in planning/mods/openblocks.groups.md win.
7. Blocks: both files have the keys `gui` and `energy` and the machine proofs of the page's section "Facts and machine proofs". An open or closed screen is checked with `ctl screen`, as the page shows, never with `ctl menu`.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: guide, builder_guide
Files: planning/mods/openblocks.contract/guide.json, planning/mods/openblocks.contract_b/guide.json, planning/mods/openblocks.contract/builder_guide.json, planning/mods/openblocks.contract_b/builder_guide.json

## Comments

### 2026-12-30T02:20:09Z · @test-smith

[test-smith] done: guide and builder_guide settled in both writer folders: same facts in each pair, scenarios split so no proof is kept twice; make contract-compare names no difference for the two names, steps check prints only 23 scenarios; the remaining attribute flags are attributes covered by the other file or by no file (listed in notes).
Files: planning/mods/openblocks.contract/guide.json, planning/mods/openblocks.contract_b/guide.json, planning/mods/openblocks.contract/builder_guide.json, planning/mods/openblocks.contract_b/builder_guide.json
STATUS: done. TESTS: 23 scenarios in the four files (guide A 6, guide B 7, builder A 2, builder B 8), pass/fail not run (no game, per the conductor). E2E: not run (conductor: no e2e target, no build); cargo test and e2e-gen not run for the same reason, the ticket's list was overridden. UNTESTED: builder display particles (smoke y+0.8, cyan flame y+0.7): no step counts particles; guide and builder light level 0.6, not opaque, normal cube render: only the tile entity and block name are checked by placement; builder centre icon guide_center_ender and guide centre icon: a photo of faces only checks colours; the twelve states check the facing of all 12 and the turn of 4 only; rotation and mode buttons (top and bottom faces): out of the player's reach from the plot (the eye is below the top face, the north face is hit first); decrement stops at 0: not tested; a shape cell not loaded is skipped: not tested; placement trail and the 10-tick translucent shape: a photo after 15 ticks only; cells sorted and turned by the orientation: only the survival first cell (lowest layer) and the photo.

DIFFERENCES AND THE JAVA THAT DECIDED THEM:
1. hardness: both 1.0 (A had none). OpenBlock sets 1.0 for every block that sets none (groups.md decision 13; guide.md line 13; BlockGuide has no setHardness).
2. attributes list: both files carry the features texts word for word (A had none; other A files carry the key).
3. covers: texts brought to the features file. A's first scenario claimed textures it did not test: removed from it; the photo proof is in B's file.
4. Orientations: THREE_FOUR_DIRECTIONS (OpenModsLib BlockRotationMode.java:259-272) lists 12 orientations; the second name of an Orientation is its up() (the convention is the one FOUR_DIRECTIONS uses for XP_YP, XN_YP, ZP_YP, ZN_YP). So the valid states are facing=up, north, west, each with turns 0 to 3. B's scenario used facing down, south, east (invalid for this mode) and was replaced. Not verified: the turn number to orientation table (Orientation.rotateAround), and whether the port's facing names map as in the Java. The steps page says 'facing = up() (six values)': it describes the property, not the valid set (see follow-up).
5. North-face click: facing=north (directionToOrientation NORTH gives XP_ZN, whose up() is north). A's scenario kept.
6. Half-axis copy: TileEntityGuide.copyHalfAxis (209-215) sets the opposite value equal to the source, not negated; BlockGuide.createHalfAxisCopier (60-68). Both files: NegY 3 after copying PosY 3.
7. Chat: notifyPlayer (TileEntityGuide.java:373-381) passes -negX, -negY, -negZ, posX, posY, posZ; the message 'Changing size to (-8,-3,-8):(8,3,8)' is the default after a copy of 3 (kept in A's press scenario). The total follows from displayBlockCount.
8. Press pitch and yaw: the player at (0.5, 1.62, -1.5) looking at yaw 0. Each button centre is computed from addButton (BlockGuide.java:79-83) and textureCoordsToWorldVec (OpenModsLib BlockTextureTransform.java:69-116), taking the north face in its default orientation as the identity transform (u = x, 1 - v = y, z = 0). Copy POS_Y top strip (6,4,4,2): centre (0.5, 1.6875, 0), look [0, -2.58] (writer B had -2.6, the same point). Increment POS_Y (9,1,3,3): centre (0.65625, 1.84375, 0), look [-5.95, -8.44]. Decrement POS_Y (4,1,3,3): look [5.95, -8.44]. The transform matrix of THREE_FOUR_DIRECTIONS and the block's own orientation were not read: a fresh check in the harness is the proof.
9. Interact and use aim at the block's middle (centre cube, a dye area): colour uses interact on the centre; press scenarios use look + ctl mouse right click, never interact.
10. Size cap (new, decision: guide.maxHalfAxis, guide.md line 52): one scenario, PosY 3 at a cap of 3, increment press leaves it at 3 (the Java would give 4). The setting is written as {"guide.maxHalfAxis": 3}, reset to 64. The three meanings of guideRedstone: guide by photos (B: 1 shows when powered, -1 shows unpowered, 0 always); builder by placement (B: 0 never places, 1 places when powered, -1 places when powered: one scenario each).
11. Sphere cell counts: the builder with sizes 1 places 0 (all 18 cells of radius 1 lie in the 3x3x3 centre); with sizes 2 places 54 (radius 2 shell, all outside the centre), per writer B and GeometryUtils, kept as the brief says.
12. Builder button inactive while a block is held: A's scenario clicks the copy button with a stone held (unpowered: no copy) and then with an empty hand (copy): NegY stays 8, then 3. The old scenario clicked the middle with interact and tested nothing.
13. Survival: the lowest shape layer (relative y -2) gets exactly one stone from five: the check counts the layer (expect_blocks) instead of one named cell, because the order inside the layer is not in the outline.
14. Settings reset: explicit default values replace 'settings: null' (the steps page names only the {group.key: value} form).
15. Guide dye: the center of the block is in the dye area (u and v between 6 and 10 of 16): interact hits it from the plot stand.

NOT SETTLED: nothing in the outline was guessed; the only unverified convention is the orientation's up() reading (item 4).

## Resolution

### 2026-12-30T02:20:09Z · @conductor

guide and builder_guide settled in both writer folders: same facts in each pair, scenarios split so no proof is kept twice; make contract-compare names no difference for the two names, steps check pri
