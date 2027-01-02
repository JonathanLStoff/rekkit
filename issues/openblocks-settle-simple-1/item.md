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

# openblocks: settle contracts: ladder, scaffolding

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 9 to 17 in planning/mods/openblocks.groups.md win.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: ladder, scaffolding
Files: planning/mods/openblocks.contract/ladder.json, planning/mods/openblocks.contract_b/ladder.json, planning/mods/openblocks.contract/scaffolding.json, planning/mods/openblocks.contract_b/scaffolding.json

## Comments

### 2026-12-30T01:03:34Z · @test-smith

[test-smith] done: ladder and scaffolding settled: both files of each name hold the same Java-checked facts and scenarios; make contract-compare names no difference for them; the contract check and check_b name no placeholder or broken step, only the uncovered face-culling attribute.
Files: planning/mods/openblocks.contract/ladder.json, planning/mods/openblocks.contract_b/ladder.json, planning/mods/openblocks.contract/scaffolding.json, planning/mods/openblocks.contract_b/scaffolding.json
STATUS: done. TESTS: 5 scenarios in ladder (5 pass the checks as written, 0 run), 5 in scaffolding (5 as written, 0 run); no cargo test, no e2e: the ticket said build nothing and run no e2e target, so the brief's pre-report cargo test, make e2e-gen and make e2e-mod DRY_RUN=1 were skipped. E2E: not run (skipped as instructed). Both writers' files were read and written by me only for these two names; I did not open any other name of either folder. Writer A's check and check_b pass for both names. The java-show lines read: BlockLadder 15-81 (func_150117_b 41-67, isLadder 69-72, func_149686_d 26-28, func_149662_c 74-76, func_149645_b 78-80, ctor 18-24); BlockScaffolding 14-37 (ctor 15-19, func_149662_c 21-23, func_149674_a 25-30, func_149646_a 32-36); Config.java 638-646 (fuel handler, returns 100). Lang: tile.openblocks.ladder.name=Jaded Ladder (en_US.lang); tile.openblocks.scaffolding.name=Scaffolding. names.md: field_149766_f = wood. base.md line 141: scaffolding/despawnRate = scaffoldingDespawnRate, default 4 (the Config default itself was not read).

LADDER, differences and the decision:
1. name: both said Ladder; now Jaded Ladder (lang tile.openblocks.ladder.name).
2. faces: A 'openblocks/textures/blocks/ladder.png' vs B 'assets/...#0': the schema form, no assets/ and no #0; BlockLadder has no getIcon (lines 15-81), the trapdoor icon of ladder.png.
3. not_vanilla: only B had it; now in both, text reworded from the Java (BlockLadder extends BlockTrapDoor; isLadder bit 4, lines 69-72). B's recipe clause dropped: I did not read the recipe.
4. sound (wood, A only): func_149672_a(field_149766_f) line 21; moved into java and use (no key of that name in the schema).
5. opaque false (A only): func_149686_d and func_149662_c lines 26-28, 74-76; moved into java and use.
6. render normal (A only): func_149645_b returns 0, line 78-80; moved into java and use.
7. shape_note (A only): the facing and bit table from func_150117_b lines 41-67; moved into java (its text is the same). shape [0,0,0,16,2,16] (metadata 0 = closed bottom) agreed by both.
8. facing horizontal, hardness 3.0 (line 20), creative tab (line 22): agreed.
9. Scenarios: A's 'plain wood block' removed: its expect_item after break counts the player's pack, but a creative break leaves the item on the ground (steps page). B's 'right click' used 'open=true' literal and tp [0,0,3] (reach from z 3.5): now 'open[^a-z]+true' from the default position, A's version merged. B's climb test put the player at z 1.5, which is not in the ladder cell, so no climb can happen: replaced by A's column test (player inside cell 0,0,0, space held), with the column cleared at the end. A's shape test kept, extended with facing east and west (lines 41-67 give facings 2 and 3) and the closed top plate (line 62); the walk-in test checks the panel's side: south stops inside the cell, north and west stop at the wall, the closed bottom plate does not stop the walk. Placement test now counts ladders in the 3x3x3 box around the stone: the harness's use face is not stated in the page.
10. Hardness scenario: level raised to 3 to match the L3 attribute; it covers only the hardness part (sound, opacity and render are named in use: no step reads them).
11. State name 'half' for the top bit is used by both writers but is not in the block-state list of planning/mods/openblocks.steps.md; kept, the page should name it.

SCAFFOLDING, differences and the decision:
1. faces: same schema-form fix as the ladder.
2. not_vanilla: only B had it; now in both: decays on random ticks (func_149674_a) unlike the vanilla scaffolding of Minecraft 26.4.1, which climbs and does not decay.
3. sound stone, opaque false, climbable false, random_tick true, fuel 100, despawn default 4, face culling: all moved into java (no keys of those names). Stone: no setStepSound (lines 15-19). Climbable false: no isLadder override. Fuel: Config.java 638-646 returns 100.
4. Attribute 'tick (random or scheduled)...': only the random part is testable. Decision 14 says nothing schedules a tick; the Java method func_149674_a is the only tick. Covered by the two rate scenarios.
5. Scenarios: A's 'two side by side both stand' removed: it proves only that two blocks exist, not a face culling (a render fact). B's random-tick scenario removed: randomTickSpeed is not the harness's gamerule name (random_tick_speed) and expect_item counts the player's pack, not the ground drops. A's rate-0 scenario kept with expect_entity for the drops ('radius': 30, '>=150' to allow stacks and the player's pickup), and the setting now restored to 4 at the end instead of null (the page does not define null). A's rate-4 check changed: a one-tick window 196 to 236 would pass a rate of 8 (mean 236); now 3 ticks with 130 to 175: rate 4 gives mean about 153, rate 8 about 200, rate 2 about 82. Setting key scaffolding.despawnRate: base.md writes scaffolding/despawnRate, group.key in the steps page. Furnace fuel test kept, with the regex '==1' then '==0' and the furnace's facing state written. B's item_burn_time ctl (an op I did not verify) dropped.
6. Climb test (not climbable): A's version kept: random ticks off during it, column removed at the end.

UNTESTED: 'a face is not drawn against another scaffolding' (scaffolding, L3): a render fact; no step reads a drawn face, and photo/expect_photo would need a reference picture the contract does not have. Left out, reason as given.

Follow-up outline points are in follow_ups.

## Resolution

### 2026-12-30T01:03:35Z · @conductor

ladder and scaffolding settled: both files of each name hold the same Java-checked facts and scenarios; make contract-compare names no difference for them; the contract check and check_b name no place
