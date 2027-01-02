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

# openblocks: settle contracts: devnull, cursor

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 9 to 17 in planning/mods/openblocks.groups.md win.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: devnull, cursor
Files: planning/mods/openblocks.contract/devnull.json, planning/mods/openblocks.contract_b/devnull.json, planning/mods/openblocks.contract/cursor.json, planning/mods/openblocks.contract_b/cursor.json

## Comments

### 2026-12-30T01:17:18Z · @test-smith

[test-smith] done: Settled devnull and cursor in both writers' folders: same top-level facts, scenarios split so each proof sits in one file, covers exact, steps in the documented vocabulary. contract-compare names no difference for the two names; writer A's contract-check and check_b name no placeholder and no broken step for them. Untestable attributes are listed in notes.
Files: planning/mods/openblocks.contract/devnull.json, planning/mods/openblocks.contract_b/devnull.json, planning/mods/openblocks.contract/cursor.json, planning/mods/openblocks.contract_b/cursor.json
TESTS/E2E: cargo test, make e2e-gen and make e2e-mod DRY_RUN=1 were NOT run: the conductor's instruction was build nothing and run no e2e target. Nothing else was built or run; the mod's tests and e2e_actions.json were not touched. Scenario split: A holds devnull registered, sneak screen, plain right-click stays in hand (level 2), fits-pickup, protected slot, stone face, snow layer, recipe; B holds full-pickup-destroys-rest, other-item pickup left alone, empty devnull takes nothing. A holds cursor in-air-stays-in-hand (level 2), registered, sneak store on a lever and activation from near, 60 blocks activates, 70 refused, setting 200 refused at 130 (cut at 128), survival 19 refused / 20 accepted, recipe seven wool; B holds creative free at 30, held cursor opens a chest from 30, recipe eight wool makes nothing. Covers of every scenario are the features.json text without the Ln prefix.

DIFFERENCES SETTLED (Java line that decided each):
(1) devnull and cursor tab: B had a tab key, A had it nowhere. Not a contract key (steps.md: tab goes into java or use). Moved to java text: ItemDevNull constructor tabOpenBlocks; ItemCursor constructor tab OpenBlocks. Removed B's tab key in both files.
(2) devnull and cursor sprite: B had openblocks:devnull ids; A had jar paths. Paths kept (steps.md texture rule), from ItemDevNull#func_94581_a and the cursor's one icon. B's devfull/devzerooverzero become openblocks/textures/items/devfull.png and devzerooverzero.png.
(3) cursor use text: A said a right click on a block 'is not activated'; B said sneaking or a block with no right-click action of its own. Java: ItemCursor#func_77648_a (ItemCursor.java:27-35) stores the tag and returns true, and only runs when the block did not activate itself (vanilla use order, sneaking skips the block's activation). B's wording kept. Air activation is server only: ItemCursor#func_77659_a (37-54, the world.field_72995_K return).
(4) cursor distance: ItemCursor#clickBlock (56-73): distance < Config.cursorDistanceLimit; creative block.func_149727_a with no cost; survival cost (int)Math.max(0, d-10) and only when cost <= XP. getDistanceToLinkedBlock (75-80): from player position to block coordinates, not the corner, so 'to the block's corner' was kept but the Java measures to x,y,z. Duration 50: ItemCursor#func_77626_a (23-25). Setting key gadgets.cursorDistanceLimit (decision 4, default 64, cut at 128).
(5) devnull use text: A's kept (both files). Java: ItemDevNull#func_77659_a (53-59) sneak gate (Config.devNullSneakGui default true); ItemDevNull#onItemUseFirst (61-83): snow layer makes the side up at the same cell; unreplaceable clicked block steps one cell along the face (ForgeDirection offset); the held ItemBlock is placed by its own onItemUse.
(6) devnull pickups (decision 11): ItemDevNull#onItemPickUp (105-134): a matching pickup goes into every matching container, the rest is zeroed when any container matched; an empty container matches nothing (containedStack null). Feature text now exact in covers.
(7) step vocabulary fixed in both: give followed by hold gave two (A devnull and cursor; B devnull) now only hold or give; sneak option and key sneak replaced by key shift down/up with wait 5 (steps.md Sneaking); insert, expect_slot as object, expect_container none, click_slot held, use_item 0.05 with sneak replaced by the documented forms; the untested key removed (not a contract key, reasons in notes); expect_blocks used where expect_block regex had no [ (placeholder rule); expect_item count written as a list.
(8) cursor and devnull ticks: no 0.5 written in summon or tp; the summon and tp pairs use integer block coords.

UNTESTED (no test, reason):
- devnull L3 'insert only at nesting depth below 7; depth above 5 gives the stack achievement': needs a devnull nested six deep; no step gives nested contents; also the achievement check needs a stat read that no step has.
- devnull L4 'renderer draws the held stack; recursion stops at depth 5 with the overload icon': drawn output, not a scenario step.
- cursor L1 'use duration 50 ticks' (covered as part of the registered scenario only by the text; no step measures a use time).
- cursor L3 'use on a block stores dimension, x, y, z and side': the tag is not readable by a step, so the store is proved by the later activation (x, y, z); side and dimension are not tested (lever ignores side; only one dimension is played).
- cursor L3 'right click in air ... loaded, same dimension': the dimension and the unloaded-chunk case are not played; the loaded and distance parts are tested.
- devnull L1 max stack 1: only the give and the count are checked; a max-stack read is not a step.
- devnull L3 protected slot: the drop part (click outside the screen) has no step; only the shift-move part is tested.

CHECKS RESULT: contract-compare: no DIFFERS for devnull or cursor. contract-check (writer A): only 'in the contract, not in the port' plus the three untestable attributes listed above (devnull nesting, devnull renderer; cursor while-held is covered only by B's file, which is allowed). check_b (writer B): only attributes covered by the other file and the level-2 requirement, which A's file meets. JSON of all four files parses.

ASSUMPTIONS THE BUILDER SHOULD CHECK when it plays these (not verified in the harness): the closed-menu reply for ctl menu is written as the word closed (the harness text does not give it); give fills the first free hotbar slot so that the cursor/devnull slot numbers 0, 1 hold in the scenarios; use takes face up; the commands 'gamemode survival', 'xp set @s 19 points', 'xp add @s 1 points'; the scenario key area takes [w, d] from x -2 and z -2; settings key gadgets.cursorDistanceLimit.

SCRATCH: target/fleet/scratch/openblocks-settle-gadgets-2 created (no scratch files written). I opened the B-folder files of devnull and cursor only, and no other name of either folder.

## Resolution

### 2026-12-30T01:17:18Z · @conductor

Settled devnull and cursor in both writers' folders: same top-level facts, scenarios split so each proof sits in one file, covers exact, steps in the documented vocabulary. contract-compare names no d
