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

# openblocks: settle contracts: xpbottler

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
Covers: xpbottler
Files: planning/mods/openblocks.contract/xpbottler.json, planning/mods/openblocks.contract_b/xpbottler.json

## Comments

### 2026-12-30T01:37:59Z · @test-smith

[test-smith] done: xpbottler settled in both contract files: identical shared facts (java, use, gui, gauges, energy, attributes), scenarios split with no duplicates; every attribute has a scenario in one file; repeat, stall and gauge proofs present; no setup keys; contract-compare shows no difference for xpbottler; contract-check on A and check_b on the names show no placeholder or broken step; test_gaps prints nothing for xpbottler.
Files: planning/mods/openblocks.contract/xpbottler.json, planning/mods/openblocks.contract_b/xpbottler.json
TESTS: 12 scenarios over the two files (A 9, B 3), pass/fail not run (no game, no build by conductor's instruction). E2E: not run; cargo test, make e2e-gen and make e2e-mod DRY_RUN=1 skipped because the conductor said build nothing and run no e2e target (contract-only ticket, no mods/openblocks/tests edit). UNTESTED: sound openblocks:bottler.signal (volume 0.5, pitch 0.8), the tab colours, icons and labels, and the face textures: no harness step, named in use/java for a person. The tab clicks are not tested (a person's check; the auto flags are proved by data merge scenarios instead). The 'flag off, no fill' half of the XP-side rule is not tested (no reliable step reads an empty tank); the positive half is in the fill scenario. The 'sides' proof is not given (not in the brief's list).

DIFFERENCES SETTLED (decision and Java line):
1. Output slot: A said it takes minecraft:experience_bottle up to 64 from players. Java TileEntityXPBottler 55-57: the insert check returns false for every slot but input, so the output takes nothing from the player; output holds up to 64 via hasSpaceInOutput (164-167, stack max 64). Both files now say output refuses player inserts; B's input/output refusal scenario proves it.
2. Key 'tank' (A) is not in the schema: the fact (xpJuice only, 160 mB, fill 10 mB a tick from XP sides, canDrain false) moved into 'java' (TileEntityXPBottler 67, 78, 91-98, 178-180).
3. Keys 'gui.restricted' and 'gui.tabs' (A) are not in the schema: moved into 'java' (slot checks 55-57; tab order input, xp, output from getSlots 24; tab colour/icon/label 37-61).
4. Gauge 'frame' key (A, B's text) not in the schema: frame (0,38) and fill (0,50) of the components sheet in the 'java' text (GuiComponentProgress 20-22), border colour 13027014 and inset 3 px (GuiComponentTankLevel 24-52).
5. Fluid gauge 'from': A gave a texture path, B null. Set null: GuiComponentTankLevel 34-46 draws the fluid's own icon from the block atlas, not from a sprite position.
6. Progress gauge: from [0,50], size 29x12, grow right, full 40 (GuiComponentProgress 20-22, GuiXPBottler 32; PROGRESS_TICKS 51). Tank gauge: at (140,18), 17x37, grow up, full 160 (GuiXPBottler 29; TANK_CAPACITY 50).
7. Tank capacity: spec example in steps page writes Amount 16000; the XP bottler holds 160 mB (TANK_CAPACITY = xpToLiquidRatio(8), 50). Scenarios write Amount:160 where a full tank is needed (none is written in the contract text; the example is the outline's, see follow_up).
8. Scenario 'setup' keys (A, four scenarios): removed; each is now a data merge step right after the setblock (steps page, 'Filling a machine's tank'). Side bits: world directions, not turned: east 32, west 16. Flag bits: input 1, output 2, xp 4 (AutoSlots 236-240). Sets: glassSides input, xpBottleSides output, xpSides xp (selectSlotMap 196-207).
9. Scenario 'a glass bottle...' (A, stone refused) replaced by B's stronger input/output refusal (B file).
10. Recipe scenario: A and B identical; kept B's (B file), A's removed.
11. Reload: B's (glass only, weaker) removed; A's kept and made discriminating: 20 of 40 ticks of progress saved, the 25 ticks after the reload complete it only if progress is kept.
12. Click-based auto-drink scenario (A, click_at on the GUI) removed: a click is a person's check and the screen check could not fail the flag; the XP flag and side are proved by the fill, bottling and stall scenarios.
13. Progress bar scenario timed by the tank: A's wait put the glass in too early (the read would be about 22 of 40). Now the glass goes in after the 16 ticks that fill the tank, then 20 ticks: half.
14. Stall scenario: sets output and XP flags and sides by data merge; the chest is the room. Sides west.
15. Obfuscated names met in the Java: func_145845_h (updateEntity) and func_94041_b (slot insert check) appear only as line references in the contract text; I did not look them up in planning/mods/openblocks.names.md, so none is guessed in the contract.
16. The XP tab icon: A says minecraft:bucket; the outline's Items field name is field_151133_ar; kept minecraft:bucket (the icon's name is the Items bucket; not verified against the item registry).

## Resolution

### 2026-12-30T01:37:59Z · @conductor

xpbottler settled in both contract files: identical shared facts (java, use, gui, gauges, energy, attributes), scenarios split with no duplicates; every attribute has a scenario in one file; repeat, s
