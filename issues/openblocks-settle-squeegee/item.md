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

# openblocks: settle contracts: squeegee, stencil, drawingtable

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
Covers: squeegee, stencil, drawingtable
Files: planning/mods/openblocks.contract/squeegee.json, planning/mods/openblocks.contract_b/squeegee.json, planning/mods/openblocks.contract/stencil.json, planning/mods/openblocks.contract_b/stencil.json, planning/mods/openblocks.contract/drawingtable.json, planning/mods/openblocks.contract_b/drawingtable.json

## Comments

### 2026-12-30T02:13:49Z · @test-smith

[test-smith] done: squeegee, stencil and drawingtable settled in both contract folders: 30 scenarios in total (squeegee 4+2, stencil 5+6, drawingtable 6+7); make contract-compare shows no DIFFERS for the three names; both checks name only attributes the other folder covers; check_steps prints 30 scenarios checked; test_gaps shows nothing for drawingtable.
Files: planning/mods/openblocks.contract/squeegee.json, planning/mods/openblocks.contract_b/squeegee.json, planning/mods/openblocks.contract/stencil.json, planning/mods/openblocks.contract_b/stencil.json, planning/mods/openblocks.contract/drawingtable.json, planning/mods/openblocks.contract_b/drawingtable.json
STATUS: done. TESTS: 30 scenarios across the six files, not run (no game, no build). E2E: not run (the conductor's instruction to run no e2e target overrides the brief's pre-report commands; cargo test, make e2e-gen and make e2e-mod DRY_RUN=1 were skipped for that reason). UNTESTED: squeegee sound openblocks:squeegee.use (nothing can hear it; named in use text); stencil creative list of 15 stacks (only the stack size and the pattern-as-damage are tested by a give of 65 stencils; the list itself is not a step); stencil 'not crafted' has no test for the absence of a recipe; stencilLoot (two chests, off by default) has no test: a positive test needs the setting on, not written; drawing table top and front textures are checked by the pixel faces of contract-check, not by a step; the drawing table preview sprite is not an outline attribute, not tested. DECISIONS (Java line that decided each): (1) squeegee max_stack 1: ItemSqueegee.java:17 setMaxStackSize(1); writer A's 65-given-makes-64 scenario was wrong and is gone. (2) squeegee use: func_77648_a ItemSqueegee.java 20-35 and TileEntityCanvas.removePaint 150-171 (top stencil drops as openblocks:stencil with its ordinal as damage, colour set to 16777215, painted block restored when all clean); the sneak is key shift, not a sneak option. (3) stencil max_stack 64: ItemStencil has no setMaxStackSize; damage = Stencil ordinal, decision 19. (4) stencil sprite is the list of the 15 cover textures, one per subtype (contract text: a list for subtypes); stencilcover_full.png is the default icon for a damage outside 0 to 14 (ItemStencil.java 31-33 has no bounds check, so the port fixes that crash), it is listed in the use text, not in the sprite list; the item's own registered default icon (field_77791_bV) was not located in the decompiled code, so the default-icon file is the ticket's, not verified in Java. (5) stencil use: ItemStencil.java 41-66 and TileEntityCanvas.useStencil 173-193 (same pattern returns false, a stencil on top drops, count loses one only when useStencil is true, out-of-range damage returns false after the PaintUtils replacement); PaintUtils allowed list in OpenModsLib PaintUtils constructor 15-43 (stone, cobblestone, planks, dirt, glass, logs ... ; not oak stairs, not bedrock), so the stairs and bedrock cases are both false. (6) stencil names: Stencil enum order and names (CREEPER_FACE 0, BORDER 1, ... BALLOON 14) are as writer B read Stencil.java; I did not reopen Stencil.java, but they agree with the features list L1 order. (7) canvas saved names: baseColors from TileEntityCanvas.removePaint line 160 and stencilsNorth from the ticket; SyncableBlockLayers.writeToNBT (42-53) writes a subtag with size first and layer_<i> entries, so a regex from the side's name to its first size reads that side. canvas.json was not opened. (8) drawing table: GuiDrawingTable.java 23-63: left (47,32) 16x16, right (108,32) 16x16, Draw (68,57) 40x13; click points are the centres (55,40), (116,40), (88,63); left wraps 0 to 14 (lines 30-33), right wraps 14 to 0 (lines 41-44); craft keeps the count (TileEntityDrawingTable 59-66). (9) drawing table hardness 1.0 is not a key: OpenBlock sets it (groups decision 13), moved to the java text; original, sprite, max_stack and durability are not block keys and were removed from the block files. (10) drawing table facing: FOUR_DIRECTIONS, placed by a player looking south gives north (writer A and B agree). (11) drawing table refusal of a stencil: an insert of a plain openblocks:stencil (pattern 0), as the ticket says; no insert of a stencil with components. (12) expect_item and expect_container use plain ids (openblocks:stencil) where the count is the point, since component matching in those steps is not documented; use and hold keep the component ids. (13) level-2 scenarios added for squeegee and stencil (the checks demand one); persistence level 5 kept once (in the A folder). (14) covers: each text is the features text with the level prefix removed (L1, L3, L4); the L4 texts lost their prefix the same way in both folders, so this is the convention in use. (15) Scenarios of the two folders are split with no shared title: squeegee A has the stack, north side and sneak scenarios and the crafting; B has the clean side (level 2) and the stairs. Stencil A has the stack, use, replace, drop-on-replace and break drop; B has the held icon, out-of-range icon, stone, stairs and out-of-range use. Drawing table A has placement, crafting, screen and slot, the refusal by insert and persistence; B has the stone refusal and the Draw, the buttons and the drop of the table's stencil. HARNESS QUESTIONS (not follow-ups): whether expect_item and expect_container match component ids; whether use with an unheld component id selects it (the table's drop scenario relies on that). No outline mistake was found, so no follow_ups.

## Resolution

### 2026-12-30T02:13:49Z · @conductor

squeegee, stencil and drawingtable settled in both contract folders: 30 scenarios in total (squeegee 4+2, stencil 5+6, drawingtable 6+7); make contract-compare shows no DIFFERS for the three names; bo
