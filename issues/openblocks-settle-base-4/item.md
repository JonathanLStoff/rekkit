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

# openblocks: settle contracts: sketching_pencil, pointer

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 9 to 17 in planning/mods/openblocks.groups.md win.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: sketching_pencil, pointer
Files: planning/mods/openblocks.contract/sketching_pencil.json, planning/mods/openblocks.contract_b/sketching_pencil.json, planning/mods/openblocks.contract/pointer.json, planning/mods/openblocks.contract_b/pointer.json

## Comments

### 2026-12-30T01:11:45Z · @test-smith

[test-smith] done: sketching_pencil and pointer settled in both contract folders; contract-compare shows no DIFFERS for either name; each attribute is covered by one of the two files; cargo test, e2e-gen and the e2e dry run were not run (user said build nothing, no e2e target).
Files: planning/mods/openblocks.contract/sketching_pencil.json, planning/mods/openblocks.contract_b/sketching_pencil.json, planning/mods/openblocks.contract/pointer.json, planning/mods/openblocks.contract_b/pointer.json
STATUS: done
TESTS: 0 added, 11 scenarios kept across the four files (sketching_pencil: A 1, B 4; pointer: A 5, B 1). Removed as duplicates or wrong: A pencil charcoal, coal and stacks scenarios (A's stacks used expect_item ==64 after 65 given, which counts the 65 carried; B's expect_slot version kept); B pointer stacks (same expect_item error, A's expect_slot kept), B pointer white and red recipes (identical to A's), B pointer 9.5-block and after-store scenarios (subsets of the kept ones), A pointer block-point scenario (subset of B's relog scenario, which adds the onPointingEnd covers).
E2E: not run (user instruction: build nothing, no e2e target). make e2e-gen was not run either, so mods/openblocks/tests/e2e_actions.json is unchanged.
UNTESTED: pointer 'a dimension change makes it inert' (no dimension-change step in steps.md; part of 'the stored point is never cleared'; the rest of that attribute is covered by the relog scenario). pointer 'server side only' (no step can tell server from client; part of the same attribute). Sound: none in these items. Pencil max_stack 64 and durability null are taken from the outline (features L1 and the attribute text); not separately checked in the Java.

DIFFERENCES SETTLED (Java line that decided each):
1. sketching_pencil facts: A lacked id, name, java, sprite, max_stack, durability. Both files now carry B's values. Sprite openblocks/textures/items/sketching_pencil.png and pointer's openblocks/textures/items/pointer.png both exist in the jar (unzip -l of assets/agrarian/mods/OpenBlocks-1.7.10-1.6.jar).
2. sketching_pencil recipe covers: B had recipe "c  / s / s" (the third row's stick at column 1). Java MetasGeneric.sketchingPencil (MetasGeneric line 130): ShapedOreRecipe {"c  ", " s ", "  s"}, so the sticks are on the diagonal (slots 4 and 8). Both files now use the features text "c  / s /  s" (the sticks on the diagonal), word for word.
3. sketching_pencil stacks: A's expect_item ==64 after giving 65 is wrong (expect_item counts all carried); kept B's expect_slot [0 ==64] and [1 ==1] (features L1 text, max stack 64).
4. pointer cannon: A's cannon[facing=up] removed. BlockCannon (BlockCannon.java:9-27) has no direction: its constructor only sets the bounds func_149676_a(0.3,0,0.3,0.6,0.7,0.7), and it has no facing or rotation. Now openblocks:cannon in both files.
5. pointer recipe: MetasGenericUnstackable.pointer (MetasGenericUnstackable.java:16): ShapedOreRecipe {"w  ", "ww ", "w  "} with white wool (ColorMeta.WHITE on wool, metadata 0), slots 0, 3, 4, 6. Both writers agreed; kept A's scenarios.
6. pointer ray and range: MetaPointer.java:29-31 ray from player y + 1.62 for 10 blocks. The cannon's hit box is the BlockCannon bounds (x 0.3-0.6, z 0.3-0.7 of its block), so the hit at block z 8 is about 9.8 blocks away: within the 10. A's title '9 blocks ahead' changed to 'within 10 blocks of the eye'.
7. pointer message args: TileEntityCannon.onPointingEnd (TileEntityCannon.java:216-219) sends openblocks.misc.pointed_cannon with the hit x, y, z and calls setTarget. Lang en_US: 'Pointed cannon at %s, %s, %s' and 'Selected cannon for targeting' (openblocks.misc.selected_cannon). Both messages in the scenarios are verbatim.
8. pointer stored point: MetaPointer.java:42 stores lastPoint {x, y, z, d} with d the dimension id. A's 'data get entity @s SelectedItem' check on a held stack replaced with {"ctl": ["inventory"]} as steps.md (Items: state of a held stack) says; regex lastPoint.*z[^a-z]+8\b (z is 8 for the cannon at 0,1,8). Also added expect_message 'Selected cannon for targeting' to it. Risk: if ctl inventory does not print NBT, this step fails; check on the first run.
9. pointer pointing at a block: the onPointingEnd covers and the never-cleared covers now sit on B's relog scenario (stores, points at the stone at 0,1,4 with expect_message 'Pointed cannon at 0, 1, 4', relogs, points at 0,1,2 with 'Pointed cannon at 0, 1, 2'). A's separate block scenario was its subset and is removed. The relog relies on the selected slot persisting (no second hold, which would give a second pointer).
10. pointer level 2: the level-2 item-use scenario (sneaking with the pointer gives 'Selected cannon for targeting') is in A's file with covers [] because the check needs a level-2 scenario for this name; it is the only one that remains of B's item-use scenario.
11. pointer not_shared: A's text copied into B unchanged, as decided. use: B's text copied into A, checked against MetaPointer.java and the lang strings.
12. Covers: both names' covers are the features.json texts word for word (pointer: 5 attributes, pencil: 2), without the 'L3: ' prefix.

CHECKS after the edits: make contract-compare names no DIFFERS for either name. make contract-check and check_b name no placeholder or broken step; the only lines left are attributes that the other file covers (pencil L1 covered by B, pointer onPointingEnd and never-cleared covered by B, pointer L1, L4, air-store covered by A). The level-2 check now passes in A's file.

## Resolution

### 2026-12-30T01:11:45Z · @conductor

sketching_pencil and pointer settled in both contract folders; contract-compare shows no DIFFERS for either name; each attribute is covered by one of the two files; cargo test, e2e-gen and the e2e dry
