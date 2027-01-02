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

# openblocks: settle contracts: trophy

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
Covers: trophy
Files: planning/mods/openblocks.contract/trophy.json, planning/mods/openblocks.contract_b/trophy.json

## Comments

### 2026-12-30T01:56:03Z · @test-smith

[test-smith] partial: trophy: both contract files now hold one settled set (same keys, same 17 scenarios). make contract-compare names no difference for trophy; the only checks left are the port-side 'missing' lines and the collision-box attribute that no step can test.
Files: planning/mods/openblocks.contract/trophy.json, planning/mods/openblocks.contract_b/trophy.json
STATUS: partial (only because the collision box attribute has no scenario, see UNTESTED).
TESTS: 17 scenarios in each file (identical), pass/fail not run: no build, no game, no e2e (the ticket said so, so cargo test, e2e-gen and e2e-mod DRY_RUN were not run).
E2E: not run.

SETTLED FROM THE JAVA (the difference, then the decider):
(1) Saved key of the kind: trophyIndex, not trophy (A wrote trophy with the kind name, B trophyIndex with the kind name as a string). Value: the enum ordinal as an int (Wolf 0, Chicken 1, Cow 2, Creeper 3, Skeleton 4, PigZombie 5, Bat 6, Zombie 7, Witch 8, Villager 9, Ozelot 10, Sheep 11, Blaze 12, Silverfish 13, Spider 14, CaveSpider 15, Slime 16, Ghast 17, Enderman 18, LavaSlime 19, Squid 20, MushroomCow 21, VillagerGolem 22, SnowMan 23, Pig 24). Java: TileEntityTrophy.java line 21 (field trophyIndex, SyncableEnum) and line 24; SyncedTileEntity.func_145841_b -> SyncMap.writeToNBT; SyncObjectScanner.registerAllFields puts field.getName(); SyncableEnum.writeToNBT line 35 writes nbt.func_74768_a(name, ordinal). Default PigZombie = ordinal 5 (TileEntityTrophy line 24). Data merges and expect_data now use these ints.
(2) Item tag: entity holds the enum name as a string (ItemTrophyBlock.java lines 24-26 and 35). Placement reads it (ItemTrophyBlock.getTrophy); the item's custom_data uses entity Chicken etc.
(3) cooldown: NBT int named cooldown on the block entity (TileEntityTrophy lines 67, 73, 78) and on the item's tag when harvested (line 90).
(4) Cooldowns returned by the behaviours (read from the class files, one each): CreeperBehavior line 10 returns 0 (explosion power 2.0, player as source, the block). SkeletonBehavior line 17 returns 0 (arrow at y+1, speed 40, random -5..+4). WitchBehavior line 14 returns 0 (blindness id 15, 70 ticks, amplifier 1, chat openblocks.misc.get_witched). BlazeBehavior line 10 returns 0 (func_70015_d(4) = 4 s = 80 ticks). CaveSpiderBehavior line 12 returns 0 (poison id 19, 200 ticks, amplifier 3). Also read: EndermanBehavior line 18 returns 10; SquidBehavior line 22 returns 10; MooshroomBehavior line 23 returns 100; SnowmanBehavior line 23 returns 10; ItemDropBehavior returns its minTicks (chicken 10000, cow, pig zombie, pig 20000) and drops with func_70099_a, a world item entity at the player, not carried.
(5) A's egg/drop checks used expect_item (carried), which is wrong: the drop is a world item entity (ItemDropBehavior.java line 29). Now: expect_entity minecraft:item at 2 ticks (pickup delay 40 keeps it on the ground), and expect_item egg ==1 after the 100-tick second-click scenario.
(6) Shape: [3.2, 0, 3.2, 12.8, 12.8, 12.8] (decided by the ticket; the Java collision box is 0..0.8 in y, BlockTrophy func_149668_a per the spec).
(7) max_stack 64 is not a block key: moved into java text; ItemOpenBlock.java extends ItemBlock with no setMaxStackSize (default 64).
(8) tile_entity and attributes keys removed from B: the outline (features.json) already holds both, and A has neither, so both files now agree. The covers texts are the features.json texts word for word.
(9) Trophies stand on y 0 (the floor is stone at dy -1), not on floating y 1 as in A; the cell in front of the player is y 0 as well.
(10) Squid: water is checked at the exact head cell (floor of feet y + 1, SquidBehavior line 14-15) with expect_block, not a box ==1: water flows over ticks and a box count can break.
(11) Enderman: B named a set-to-10 but never set it; the click sets it (EndermanBehavior returns 10), so the scenario now reads 1-9 right after the click and 0 after 15 more ticks.
(12) Creeper: the cooldown is not read after the explosion (the blast can destroy the trophy itself); only the glass beside it is checked.
(13) Second click: the 100-tick scenario checks cooldown 98xx, because a reset would read 99xx; B's 9[89]xx matched both.
(14) Amplifiers of witch (1) and cave spider (3) and the durations are in the Java but not checked: expect_effect is a plain regex on the effect name (harness.md line 96) and no planning page gives the reply format; only the effect name is checked.
(15) Harvest: the dropped item must read entity Chicken and cooldown 99xx; the pick-block path is not tested by any step in these files.

DONE CHECKS: make contract-compare MOD=openblocks names no trophy difference. contract-check (A) and py -3 target/fleet/check_b.py trophy name only 'missing in the contract, not in the port' (expected: no code) and the collision attribute.

COVERAGE (features.json texts):
- registered, four directions, creative only (no recipe), creative list shows all 25 kinds: covered by the four-direction scenario. The creative list and the absence of a recipe are not tested: no step reads the creative tab, and no step can show that nothing crafts a trophy.
- 25 kinds kept as a component of the item...default PigZombie: covered by the item-placement scenario (chicken, facing north, trophyIndex 1) and the no-item scenario (PigZombie, trophyIndex 5).
- collision box 0.2..0.8 wide and 0.8 tall; selection box to 1.0 tall; not opaque: NOT covered by any scenario (UNTESTED). No step measures a collision box or opacity; the shape key carries the box and the harness checks shape.
- picking the block or harvesting it...: covered by the harvest scenario (one item, entity Chicken, cooldown 99xx, no normal drops since exactly one item entity).
- click (server) ... zero ... return value: covered by the chicken click and the second-click scenario. The living sound is not testable (no sound in the harness); it is in use.
- the tick behaviour runs... counts the cooldown down to zero: covered by the enderman scenario.
- each kind draws its mob as boxes...: covered by the chicken photo only (min_changed 40). The other kinds' scale, offset and facing are not tested by a step.
- each of the 25 kinds has its click behaviour and cooldown...: covered by the enderman, creeper, skeleton, blaze, cave spider, witch, squid, mooshroom, snowman and wolf (none) scenarios, plus the chicken drop. Cow, pig and pig zombie use the same class as the chicken (ItemDropBehavior) and are not each tested; their item and cooldown constants are in the java text.

FOLDER: I read writer B's file (the third reader's right); I did not open any other writer file.

## Resolution

### 2026-12-30T01:59:50Z · @conductor

Landed in 8f4fd40f: both files agree. The creeper scenario was corrected (the explosion breaks no blocks). Not measurable by a step: the collision box.
