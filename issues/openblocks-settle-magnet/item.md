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

# openblocks: settle contracts: player_magnet, mounted_block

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
Covers: player_magnet, mounted_block
Files: planning/mods/openblocks.contract/player_magnet.json, planning/mods/openblocks.contract_b/player_magnet.json, planning/mods/openblocks.contract/mounted_block.json, planning/mods/openblocks.contract_b/mounted_block.json

## Comments

### 2026-12-30T02:11:17Z · @test-smith

[test-smith] done: player_magnet and mounted_block contracts settled in both folders: 12 magnet scenarios and 14 mounted-block scenarios (26 in all, check_steps prints 26); the two files agree on attributes_values, use and java; compare and both checks name no problem for these names.
Files: planning/mods/openblocks.contract/player_magnet.json, planning/mods/openblocks.contract_b/player_magnet.json, planning/mods/openblocks.contract/mounted_block.json, planning/mods/openblocks.contract_b/mounted_block.json
TESTS: 26 scenarios in total (player_magnet: A 6, B 6; mounted_block: A 9, B 5); E2E: not run (ticket checks only: contract-compare, check_b, check_steps, contract-check A); UNTESTED: player_magnet features L1 spawn data (owner id, isMagic, client binding on entity load): no step sees it; L1 registration part (tracking range 64, update 1, size, rider growth): only existence is proved; L3 rider refusals (no sitting, no dismount in water, rider cannot use it): no step can see them, the pick and release part is covered by the one-rider scenario; mounted_block L1 spawn data (hasGravity, slots 11 and 12) and the state payload: client-side, no step; L3 fitted state (level_update_from_neighbour_shapes) has no scenario: a fence or similar needs MagnetWhitelists block defaults (Config, not read); L3 unknown name removes it and unreadable state: port-only paths; L3 failed spawn puts the block back and half chest drawn as one chest: no step reaches them. DIFFERENCES SETTLED: (1) attributes_values: both files {} (EntityMagnet and EntityMountedBlock have no extra attributes; schema allows it for entities). (2) use: one text in both, written from EntityMagnet.java 149-179 and 235-237 and EntityMountedBlock/EntityBlock 183-229; writer B's use claimed isAboveTarget has no canMagnetPickEntities check, but EntityMagnet.java 235-236 has it (decided by the Java: outline right). (3) Left click: ItemCraneControl.onEntitySwing 48-58 toggles the magnet on every swing (debounced), onLeftClickEntity 60-62 returns true: so picks use {ctl mouse left click} and the control's left click on a pig or block is not an attack; 'attack' and 'break' steps removed. (4) pig lift: summoned on the floor at [0,0,0], not [0,1,0]: the magnet's feet are 1.05 (EntityPlayerTarget.getTarget 265-275: player top minus crane 0.25 minus magnet 0.5), so a pig at y 1 would rise only 0.05. (5) positions: B's absolute pig y < 0.5 (world y 100 floor) changed to a difference with the saved start (steps.md); B's data steps changed to command with save. (6) B's 'registered' summon test removed: a summoned magnet has no owner and is removed on its first tick (EntityMagnet.func_70071_h_ 81-84), so it is racy; A's worn-backpack registration kept. (7) duplicates: A's reload-only test kept beside B's owner-less removal (different proofs); A's and B's hanging tests merged into B's (x, y and z checked, tighter); B's turn test kept; B's pig-carry test merged into A's lift test; B's damage test used attack, which is cancelled by the control (ItemCraneControl.onLeftClickEntity returns true) and was replaced by the command damage (EntityBlock.func_70097_a 263-270); A's damage test extended with a chest drop check. (8) B's stone-and-bedrock 'break' tests replaced by click tests (no break: steps.md); the bedrock was unexplained and is gone. (9) void test: tp by integers 0 -600 0 (no 0.5). Risk: a carried block moved below -500 may be reset by the magnet's rider update before its tick: the scenario is unverified. (10) the no-free-cell case is a new test: the release by the control is refused while its cell is not air (toggleMagnet canRelease), so the test fills the seven cells after the pick and ends the magnet by the backpack coming off (EntityBlock tryPlaceBlock 183-214, dropBlock 216-229, the fix adds the contents). (11) placement cell: a block released at the magnet base (1.05) goes to its own cell (0,1,0), the Java's floor rule (EntityBlock.func_70071_h_ 166-170); A's expectation kept. (12) chests are set with facing=north written out (steps.md rule). (13) covers: every covers text equals the features text without the L3 or L4 prefix; A's furnace text had a stray L3 prefix (fixed); the death, relog and chunk pig scenarios cover none: they prove the backpack's attribute, which is not this entity's. (14) The EntitySmoothMove member was not found by java-show (name guessed, not found): the 40-tick catch-up and the 2.5 block cap are taken from the features text, not checked against the library's Java. Decisions 1, 2, 3, 5, 6, 9, 12, 13 of openblocks.groups.md used: never floating, contents dropped, length clamp (use text), pick order, left click on entity, whole state, once.

## Resolution

### 2026-12-30T02:11:17Z · @conductor

player_magnet and mounted_block contracts settled in both folders: 12 magnet scenarios and 14 mounted-block scenarios (26 in all, check_steps prints 26); the two files agree on attributes_values, use
