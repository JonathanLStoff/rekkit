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

# openblocks: settle contracts: autoenchantmenttable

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
Covers: autoenchantmenttable
Files: planning/mods/openblocks.contract/autoenchantmenttable.json, planning/mods/openblocks.contract_b/autoenchantmenttable.json

## Comments

### 2026-12-30T01:39:23Z · @test-smith

[test-smith] done: autoenchantmenttable settled in both contract folders: one set of facts, 18 scenarios split 12 (A) and 6 (B), with the enchant, fill, sides, flags, stall, repeat and gauge proofs. contract-compare names no difference; no placeholder or broken step in either check.
Files: planning/mods/openblocks.contract/autoenchantmenttable.json, planning/mods/openblocks.contract_b/autoenchantmenttable.json
TESTS: 18 scenarios written (A 12: placed, input plain, input refuses enchanted, output refuses pickaxe, max level 8, max level 0, default level 1 drains 340, 339 enchants nothing, target 10 enchants nothing, repeat (3 books -> 3 enchanted books, drain 1700 each), stall (full output stops, chest makes room), gauge (full and half fill photos); B 6: input side pulls from chest, no side/flag keeps chest item, XP side fills 80 mB a tick and then the whole neighbour tank, XP side without XP flag leaves neighbour alone, inventory kept across reload, tank/sides/flags/targetLevel kept across reload). Pass/fail not run: the conductor said build nothing and no e2e target. E2E: not run (cargo test, make e2e-gen and make e2e-mod DRY_RUN=1 skipped on the same instruction). Facts settled from the Java: (1) gauge: A had "from": [0,0]; removed. GuiComponentTankLevel (OpenModsLib GuiComponentTankLevel.java 26-48) draws a fluid quad from the fluid's icon, no sheet offset, so no 'from'. (2) java text: B's fuller text kept; func_149662_c is isOpaqueCube in names.md (BlockAutoEnchantmentTable.java 23-25, false); func_149747_d (BlockAutoEnchantmentTable.java 60-62, false) has no entry in names.md, so it is named without a meaning. Shape 0,0,0,16,12,16 from setBlockBounds 1 x 0.75 x 1 (line 19). Render BOTH and no facing (no onBlockPlacedBy) from lines 20 and the class outline. (3) tank capacity getLiquidForLevel(30): TileEntityAutoEnchantmentTable.java 54; Config.xpToLiquidRatio = 20 (Config.java 328-329); getExperienceForLevel(30) = 825 (EnchantmentUtils.java 83-84): 16500. (4) enchant drain is getLiquidForLevel(targetLevel), not a fixed 16500: TileEntityAutoEnchantmentTable.java 129-142 (340 at level 1, 1700 at 5, 3400 at 10). Enchant needs tank >= that, input present, output empty, calcEnchantability(input, power, true) >= target (126-133). (5) max level: onInventoryChanged 333-342; with empty input it uses enchantability 30; calcEnchantability (EnchantmentUtils.java 22-33) with power 0 gives 8 for any enchantability above 0 and 0 for 0: iron pickaxe 8, stone 0, lang 'Max. Level: %d' (en_US.lang openblocks.gui.max_level). (6) input refuses enchanted: anonymous inventory 63-67; output refuses every insert (only input overridden): take only. Container slots (18,40) and (100,40): ContainerAutoEnchantmentTable.java 11-12. (7) sides and flags: AutoSlots order input 1, output 2, xp 4 (enum 353-357); auto input from inputSides 120-124; auto output to outputSides 114-118; XP fill fillFromSides(80) from xpSides only with the xp flag, 105-112. Test defaults: no sides, flags 0 (SyncableSides/SyncableFlags have no default set in createSyncedFields 91-99; not checked further). Slider 1 to 30 default 1 (GuiAutoEnchantmentTable.java 37; SyncableInt(1) line 96). (8) Test value of 8 for pickaxe with no bookshelves is the power-0 branch of (5), not a bookshelf test. (9) Covers texts are the features.json texts without 'L3: ' or 'L4: ', unchanged; both files have the same facts. Duplicates: the A enchanted-input, plain-input, and output-refuse scenarios are the stronger forms (hold + keep); the B give-based duplicates and A's stone output test are deleted; the empty-tank no-enchant test is replaced by the 339 one (stronger). Not tested, with reason: (a) client bookshelf particles and the floating book renderer: client-only visuals, no step can check them; no file covers that attribute. (b) max level from bookshelf power and the level-30 drain of 16500: power needs 15 shelves in the ring, and the per-shelf power is not in either decompiled folder, so only the power-0 part and the enchantability part are tested. (c) the sound: none (the block plays none; the use text says so). The attributes 'fills its tank...', 'three side sets...' and 'saves ...' are covered in B only; contract-check on A names them as other-file gaps, which the ticket allows. Grep of test_gaps for autoenchantmenttable prints nothing.

## Resolution

### 2026-12-30T01:39:23Z · @conductor

autoenchantmenttable settled in both contract folders: one set of facts, 18 scenarios split 12 (A) and 6 (B), with the enchant, fill, sides, flags, stall, repeat and gauge proofs. contract-compare nam
