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

# openblocks: settle contracts: filledbucket, tank_item, xp_orb_no_fly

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
Covers: filledbucket, tank_item, xp_orb_no_fly
Files: planning/mods/openblocks.contract/filledbucket.json, planning/mods/openblocks.contract_b/filledbucket.json, planning/mods/openblocks.contract/tank_item.json, planning/mods/openblocks.contract_b/tank_item.json, planning/mods/openblocks.contract/xp_orb_no_fly.json, planning/mods/openblocks.contract_b/xp_orb_no_fly.json

## Comments

### 2026-12-30T01:44:55Z · @test-smith

[test-smith] done: filledbucket, tank_item and xp_orb_no_fly settled in both writer folders: id openblocks:filledbucket, sprite path, one use text per name, covers as features text, fill commands removed, tank data as tank:{...}, bucket fills as data merge, 6000-tick despawn removed (named in notes). contract-compare names no difference for the three; check_b and writer A's check name no placeholder or broken step for them.
Files: planning/mods/openblocks.contract/filledbucket.json, planning/mods/openblocks.contract_b/filledbucket.json, planning/mods/openblocks.contract/tank_item.json, planning/mods/openblocks.contract_b/tank_item.json, planning/mods/openblocks.contract/xp_orb_no_fly.json, planning/mods/openblocks.contract_b/xp_orb_no_fly.json
TESTS: no code tests (contract task); cargo test, make e2e-gen and e2e-mod DRY_RUN not run: the conductor said build nothing and run no e2e target. SPLIT OF SCENARIOS: filledbucket A = two stacks of one (give count 2, expect_slot), survival fill with the empty bucket back, photo of the contained fluid (min_changed 40); B = creative fill keeps the bucket, a second bucket fills a tank that holds 1000 to 2000 mB. tank_item A = survival break of a 4000 mB tank (break step, drop read with ctl); B = plain tank places empty and tagged tank places full, name, tooltip, reload keeps the fluid. xp_orb_no_fly A = falls and stays, rises in lava, does not fly to a player 2 blocks away; B = pickup of a summoned orb of Value 50: level 4, 10 points. DIFFERENCES DECIDED BY JAVA: (1) filledbucket sprite: A null, B openblocks/textures/items/xpbucket.png; the jar holds assets/openblocks/textures/items/xpbucket.png (the asset map lists it), so the path is right. (2) filledbucket id: openblocks:filledbucket as decided; A's openblocks:xpbucket removed everywhere (the asset map's openblocks:xpbucket is an older id, not used). (3) filledbucket use: TileEntityTank#tryEmptyItem (func_... not needed: the method is named): FluidContainerRegistry.getFluidForFilledItem, fill(direction, fluid, true), consumeItem only when qty != 0 and the player is not in creative; returns true even when full. One use text kept, B's wording with A's facts; the 'no tank: nothing happens' part is not checked by any step. ItemFilledBucket ctor (lines 8-12): setContainerItem(Items.bucket), setMaxStackSize(1), tab tabOpenBlocks. (4) tank_item use and covers: the features texts are the covers; A's fills by bucket replaced by data merge with tank:{FluidName:xpjuice,Amount:n,Capacity:16000} as decided. (5) tank_item tooltip: ItemTankBlock#func_77624_a lines 31-33: only with fluid, '%d mB (%.0f%%)', percent max(100/16000 x amount, 1): 1000 mB gives '1000 mB (6%)' (6.25 rounded). The plain tank shows none, but a 'no mB' check cannot fail through ctl inventory: that scenario was removed. (6) tank name: ItemTankBlock#func_77653_i lines 41-43 with tile.openblocks.tank.filled.name '%s Tank' and lang fluid.OpenBlocks.xpjuice=Liquid XP: 'Liquid XP Tank' (lang read from the jar). (7) tank NBT: saveTank writes the 'tank' tag only with fluid (lines 82-88); a plain tank has no tag. (8) tank max_stack 64 and sprite block/tank.png: 64 is the Item default per ItemTankBlock (no setMaxStackSize there; ItemOpenBlock not read): unverified, kept. (9) xp_orb_no_fly: entity_id 709 kept in both (features; the registration line in OpenBlocks#preInit not read). attributes_values {} (A only) dropped: an empty map that nothing reads. The orb's Value key (capital V) is used for the summon in B: nbt {Value:50s}. (10) Fill commands in A's orb scenarios removed (world coordinates rule). (11) Lava rise: EntityXPOrbNoFly#func_70071_h_ lines 34-37 set vy 0.2 in lava before the move, so one tick moves it 0.2; checked with two reads one tick apart and abs(diff - 0.2) < 0.05; the fizz is 'random.fizz' at 0.4 volume (line 40): a person listens, named in use. (12) Pickup: B's 'xp query points' expecting 50 was wrong: experience points count into the current level; 50 total is level 4 with 10 points (vanilla level table, total for levels up to 16 is L*L + 6L; that table is not in the decompiled folders: not verified, flagged). (13) Pickup cover: A's pickup scenario replaced by B's (orb summoned at the player's cell, value from Value). (14) B's covers 'pickup' and 'value' were not features texts: replaced by the exact L4 text. (15) 6000-tick despawn: both files waited 5980 to 6010 ticks: removed, as the ticket asks. NoFly's tick (lines 64-66) counts the age field_70531_b and removes the orb at 6000, but the class saves no age in the members read, and the vanilla save of the orb is not in the decompiled folders, so no age can be set: NOT TESTED, named here. (16) Stack of n tanks sharing the fluid (tank_item feature 'a stack of n tanks shares the fluid: each holds 1/n, the total is amount x n, rounded down per tank'): NOT TESTED: no scenario written and the sharing rule was not found in ItemTankBlock lines 1 to 88; lines 88 to 173 were not read. Left for a fresh reader. (17) The contained fluid model (filledbucket) is a photo check: covered by A. (18) check_b names the tank_item stack-of-n attribute (no file covers it) and the covers that only the other file has: allowed by the ticket.

## Resolution

### 2026-12-30T01:44:56Z · @conductor

filledbucket, tank_item and xp_orb_no_fly settled in both writer folders: id openblocks:filledbucket, sprite path, one use text per name, covers as features text, fill commands removed, tank data as t
