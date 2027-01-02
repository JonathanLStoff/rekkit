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

# openblocks: settle contracts: tasty_clay, wrench

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 9 to 17 in planning/mods/openblocks.groups.md win.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: tasty_clay, wrench
Files: planning/mods/openblocks.contract/tasty_clay.json, planning/mods/openblocks.contract_b/tasty_clay.json, planning/mods/openblocks.contract/wrench.json, planning/mods/openblocks.contract_b/wrench.json

## Comments

### 2026-12-30T01:23:56Z · @test-smith

[test-smith] done: Settled tasty_clay and wrench in both contract folders: one use, java, name and not_shared text per name; recipes and facing decided from the Java; duplicate and wrong scenarios removed; every covers text checked against the features file.
Files: planning/mods/openblocks.contract/tasty_clay.json, planning/mods/openblocks.contract_b/tasty_clay.json, planning/mods/openblocks.contract/wrench.json, planning/mods/openblocks.contract_b/wrench.json
STATUS: done. TESTS: no Rust tests (contract ticket). E2E: not run, the conductor said build nothing and no e2e target; cargo test, e2e-gen and e2e-mod DRY_RUN from the brief were skipped for the same reason. CHECKS: make contract-compare names no DIFFERS line for tasty_clay or wrench. Writer A's check (contract-check VERBOSE) names no problem for wrench; for tasty_clay it names only L3 and L5 (covered by writer B's file, allowed). check_b names only L1 for tasty_clay and L1, L3 x3 and a level-2 for wrench, all covered by writer A's file (allowed). No covers text differs from planning/mods/openblocks.features.json (checked by eye). Level-2 scenarios: tasty_clay has one in A (right-clicking eats it up) and B has its level-2 negative; wrench has A's blockbreaker click.

NAMES (Java decides): Config.java 789-791 builds the tasty clay recipe as ShapelessOreRecipe(new ItemStack(tastyClay, 2), clay_ball, milk_bucket, cocoa) where cocoa = ColorMeta.BROWN.createStack(Items.dye, 1), i.e. brown dye, minecraft:brown_dye; so writer A's cocoa_beans scenario was wrong and is removed; B's brown_dye recipe kept. Config.java 833-835: shaped iii / iii with ingotIron, output 1, i.e. SIX ingots; writer B's nine-ingot recipe was wrong, fixed to six in B's file; writer A's two-row six scenario removed as duplicate. Items.field_151119_aD = clay_ball, field_151117_aB = milk_bucket, field_151100_aR = dye (names.md).

DIFFERENCES AND DECISIONS:
1. tasty_clay use: A 'eat (always, even when hungry is full)...' vs B 'right-click and hold to eat (32 ticks)...no sound is checked'. Merged: hold-to-eat 32 ticks (ItemTastyClay sets no duration, so the ItemFood default applies; that default is vanilla and not in the decompiled folders), always edible (ItemTastyClay constructor sets always-edible), food 1, saturation 0.1, not wolf food (ItemTastyClay line 12: super(1, 0.1F, false)), one brick added (line 20), dropped on death up to 16 (BrickManager.java 40-43). B's 'no sound is checked' dropped: no Java line says anything about the sound.
2. tasty_clay java: A 'ItemTastyClay' only; B's long text kept and corrected (stack 64 and food 32 ticks are defaults, the class sets neither). Obfuscated hook names are not written in the contract: func_77849_c, func_77848_i, func_77637_a are NOT in planning/mods/openblocks.names.md (func_77625_d, func_70093_af, func_147439_a, func_77648_a, func_77659_a are there), so the hooks are named by what they do.
3. tasty_clay name: A none, B 'Tasty Clay'. Both now 'Tasty Clay' (lang item.openblocks.tasty_clay.name=Tasty Clay).
4. tasty_clay recipe scenario: A used cocoa_beans, wrong (see NAMES); B's brown_dye kept with reload. B's negative (clay ball and milk bucket alone make nothing) kept.
5. tasty_clay brick scenarios: B's exact one-brick check (covers the L3 text) kept; A's 'dying after two eaten...drops two bricks' kept with covers [] (it proves the death drop in BrickManager, a use-text fact, not a second L3 proof). A's 'eat at full hunger' (L1 covers) kept; B's identical eat scenarios removed; B's registration scenario removed (A's L1 scenario holds and eats it).
6. wrench name: A none, B 'Wrench'. Both now 'Big Metal Bar' (lang item.openblocks.wrench.name=Big Metal Bar; decision 8 of the outline).
7. wrench not_shared: wording differed (A names the sneak-only set and the levers; B names the rotation modes); merged, both facts kept, valid key per the schema.
8. wrench facing (the one that decides which side a turned block faces): OpenModsLib BlockRotationMode, SIX_DIRECTIONS calculateToolRotation (lines 240-241) returns directionToOrientation(clicked side), so a click on the east face of a six-direction block gives facing=east; FOUR_DIRECTIONS (lines 178-184) sets a horizontal clicked side, and UP/DOWN turn about the vertical (lines 185-188). SIX is used by BlockBlockBreaker (line 19), so writer A's blockbreaker east/north scenarios are exact and kept. B's 'turns about the clicked face' is wrong for SIX and horizontal FOUR; use text now says 'turns so its facing is that side'.
9. wrench xpbottler scenarios (B, two of them): expect facing north|east|west, not exact; removed as duplicates of the blockbreaker proof. The xpbottler's rotation mode is not verified here.
10. wrench 'chat' claim in B's use text: no Java line sends a chat message; ItemWrench line 62 only swings the arm. Removed.
11. wrench lever/button/chest: A 'turned only while sneaking' rephrased from ItemWrench lines 56 and 35-36: without sneaking the wrench does nothing to them (the block gets the click); sneaking bypasses the block's own right-click (doesSneakBypassUse true). Whether the wrench turns a vanilla lever is decided by Forge's default Block.getValidRotations, which is not in the two decompiled folders; the scenarios expect no turn and no switch (A's sneaking-lever scenario now also checks powered=false). That expectation is an assumption until a game run shows it.
12. wrench scenarios: A's plain lever, sneaking lever (merged with B's sneaking-lever check), stone button, chest and blockbreaker scenarios kept; B's plain lever, sneaking lever, stone button and eight-ingot negative removed as duplicates; A's gap negative kept, renamed. B's one remaining scenario is the six-ingot recipe with a chunk reload (the stronger version).

STEP RULES CHECKED: no sneak option, no give followed by hold in these files (A's wrench give has no hold), no 0.5 in summon or tp, states written out in every setblock (facing, face, powered, orientation), regex patterns keep property next to value, every scenario can fail (blockbreaker north/east, lever powered, button powered, chest menu, recipe counts).

UNTESTED (spec items with no test, with reason): tasty_clay food 1 and saturation 0.1 (no step sets or reads the food level); tasty_clay not wolf food (no wolf step); tasty_clay brick cap at 16 on death (needs 17 eats; not in either file); tasty_clay sound (the harness has none; not in the Java); wrench 'held full 3D' and 'creative tab OpenBlocks' (no step checks the held model or the tab; covered in the L1 text only); wrench 'player swings' (no step reads the arm swing; the text stays in the use text only); wrench lever/button/chest 'no turn' is unverified against Forge's default (see 11).

## Resolution

### 2026-12-30T01:23:57Z · @conductor

Settled tasty_clay and wrench in both contract folders: one use, java, name and not_shared text per name; recipes and facing decided from the Java; duplicate and wrong scenarios removed; every covers
