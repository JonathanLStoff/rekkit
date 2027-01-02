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

# openblocks: settle contracts: crane_control, crane_backpack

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
Covers: crane_control, crane_backpack
Files: planning/mods/openblocks.contract/crane_control.json, planning/mods/openblocks.contract_b/crane_control.json, planning/mods/openblocks.contract/crane_backpack.json, planning/mods/openblocks.contract_b/crane_backpack.json

## Comments

### 2026-12-30T02:09:35Z · @test-smith

[test-smith] done: crane_control and crane_backpack settled: both folders hold the same flat file for each name (13 and 12 scenarios); contract-compare names no difference; check_steps prints only 50 scenarios checked; check_b and contract-check name only the expected missing-in-port lines; every covers entry is the features text without the L-prefix and no attribute is uncovered by both files.
Files: planning/mods/openblocks.contract/crane_control.json, planning/mods/openblocks.contract_b/crane_control.json, planning/mods/openblocks.contract/crane_backpack.json, planning/mods/openblocks.contract_b/crane_backpack.json
STATUS: done. TESTS: not applicable (contract mode; no test files written). E2E: not run (user: build nothing, no e2e target; cargo test, make e2e-gen and make e2e-mod DRY_RUN were skipped for the same reason). UNTESTED: see the list at the end. Both writer folders were read and edited by the third reader as the ticket allows; each name's two files are byte-identical. Decisions 1 to 19 of openblocks.groups.md: none is about the crane; 16 (state names) and 19 (damage) were checked and are kept. Lang: no obfuscated name was needed (all Java names were resolved in the outline; names.md not consulted).

DIFFERENCES SETTLED (writer A vs writer B) and the Java line that decided each:
1. crane_backpack armor: A 6, B none -> 6. ItemCraneBackpack.java 27 super(ArmorMaterial.IRON, 2, 1). The vanilla IRON chest value is not in the decompiled folder; kept as A wrote it.
2. crane_backpack durability: A 240, B null -> 240, same line 27 (vanilla durability of an iron chest piece; not in the folder).
3. crane_backpack toughness 0 (only A): kept; no Java line sets it (1.7.10 has no toughness).
4. crane_backpack worn: A had minecraft:movement_speed 0.1 -> removed; worn is now minecraft:armor 6 only. ItemCraneBackpack.java 27-80 sets no speed modifier and onArmorTick 52-75 changes none.
5. use texts (both files): one text in both, written from ItemCraneControl 37-121, ItemCraneBackpack 22-81, CraneRegistry 9-86 and EntityMagnet 78-107, 149-196, 235-282; Config.java 690-696 and 698-709 for the recipes.
6. crane_control held click: ctl mouse right down, wait, ctl mouse right up (brief point 1). use_item true = one press (ItemCraneControl 64-72). The number form is not used: the steps page keeps it for eating, and the crane's use lasts 72000 ticks (func_77626_a 81-83), so there is no repeat.
7. crane_control left click: ctl mouse left click after look (brief point 1); B's break and attack steps are gone (break moves the player).
8. crane_control stone: A's 40 ticks of hand mining cannot fail (vanilla hand mining of stone takes about 150 ticks, from hardness 1.5 without a tool, outside the decompiled folder). Now 200 ticks of mouse down, expect air and no item; a diamond pickaxe control then drops it. canHarvestBlock false: ItemCraneControl 118-120.
9. crane_control press without backpack: use_item 1 -> use_item true (one press).
10. crane_control shift control: A's sneak pair kept as a held-click test with boringMode true (ItemCraneControl 67: Config.craneShiftControl ? sneaking : !isExtending); new scenario with boringMode false proves that every press flips, starting from retracting (Data.isExtending default false, CraneRegistry 62-65).
11. crane_control line: 0.25 to 10.0 exactly (brief point 2, decision): 110 held ticks, y0 - ymax in [9.70, 9.77], back to y0 within 0.05. The Java's 10.05 (CraneRegistry.Data.updateLength 79-80) would give 9.80 and fail this. Magnet heights are read as differences from a saved start (world coordinates).
12. crane_control left click debounce: A's second click came 12 or more ticks after the first, so it was outside the 5-tick window and tested nothing. Now a click 2 ticks after the first is ignored (hasClicked 40: currentTime - lastClick <= 5), and a click after 20 ticks drops the pig.
13. carried pig height: a pig carried by the magnet has the magnet's bottom: player top 1.8 - length 0.25 - magnet height (fixSize 112: 0.5 + pig 0.9 = 1.4) = about 0.15 above the ground (getTarget 273). A's and B's absolute '> 0.5' would fail on the Java and broke world coordinates. Tests compare with a saved start and use > 0.05 (lifted) and < 0.05 (landed).
14. crane_control sheep: A's h1 >= h0 passes with no hit at all. Now a look [0, 20] at a sheep two blocks ahead, and h1 == h0 (onLeftClickEntity 60-62 returns true).
15. crane_backpack magnet position: A's loose ranges (1.8 to 2.2 in z; 0.9 to 1.2 in y) replaced by 2.0 +- 0.1 in z and 1.05 +- 0.1 in y: target = player + 2 along yaw + 90 (EntityPlayerTarget.getTarget 271-272), y = feet + height 1.8 - length 0.25 - magnet height 0.5 (273; fixSize 115 for an empty magnet).
16. crane_control icon: B's photo region [0.55, 0.6, 1.0, 1.0] kept. B's max_changed key is not a harness key (the harness has min_changed only, harness.md expect_photo), so its negative 'pig_unworn' check is dropped. New down/up scenario (getIcon 98-99: iconDown while extending, iconUp while retracting).
17. crane_backpack collision (A's tests were unsound): tp y 1 put the feet at block 1, so the probes at feet + 1.82 missed the stone at block 1 (the stone must be hit at height 1.82: feet 0). A's off test relied on the default and A's on test left the setting on for the next scenario; A's checks were in plot coordinates ($zc + 1.5, rule: world positions). Now: tp [0, 0, -1] (feet 0), start saved as sz; on expects the player back at sz (onArmorTick 62-67 restores prevPos saved on a clear tick, 69-72); off sets the setting false and expects 1.0 further. The on-line setting change is the port's (user point 3); the Java's 'not on-line modifiable' is the features entry crane_collision_check, not one of these names.
18. crane_backpack magnet recreation (new): kill the magnet, expect one back (CraneRegistry.ensureMagnetExists 18-26).
19. crane_backpack speed: A's attribute get 0.1 replaced by B's walk_speed comparison (measured movement; harness walk_speed step). Wear: gamemode survival first (creative takes no damage); 4 damage = 1 point of wear (vanilla, not in the folder). Protection: a bare hit of 6, then a worn hit of 6, expect the worn one to be smaller (vanilla armour, not in the folder).
20. crane_backpack removal: A's and B's absolute '> 0.5' replaced by differences from the saved pig height; item replace armor.chest air, magnet count 0, pig down again.
21. Step syntax: covers exact (features text, no L-prefix); no sneak option; give not followed by hold; all magnet and pig reads use data entity with a path (no selector x/y/z); look used for the sheep.

UNTESTED (no step or no Java to test it):
- crane data (length 0.25) on both sides: the client copy is not readable by a step (crane_backpack 'creates the player's crane data'); the magnet's existence is tested.
- chest-only: equip uses item replace, which bypasses isValidArmor (ItemCraneBackpack 31-33), so a head or legs equip cannot be refused by a step.
- crouch moves the arm and the arm follows the head yaw (ModelCraneBackpack): only the back view is photographed.
- the collision probes at 1.3333 and 0.6667 blocks: one wall tests the 2.0 probe; each probe needs its own wall.
- the default of doCraneCollisionCheck (off): both collision scenarios set the value explicitly, so the default itself is not proven.
- the removal by death, logout and dimension change: only the removal by taking the backpack off is played.
- the magnet is the holder's own: a single player cannot show another player's magnet.
- 'else idle' of the icon: the photo steps have min_changed only, no negative check.
- armour protection and durability as values: only the behaviour (one point of wear, a softer hit) is measured; 240 and 6 are not in the decompiled folder.
- the creative tab, the sprite and the stack size of a block of the item: contract-check covers them, not the scenario.
- sound: none, the harness has none.

## Resolution

### 2026-12-30T02:09:35Z · @conductor

crane_control and crane_backpack settled: both folders hold the same flat file for each name (13 and 12 scenarios); contract-compare names no difference; check_steps prints only 50 scenarios checked;
