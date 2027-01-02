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

# openblocks: settle contracts: flag, donation_station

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
Covers: flag, donation_station
Files: planning/mods/openblocks.contract/flag.json, planning/mods/openblocks.contract_b/flag.json, planning/mods/openblocks.contract/donation_station.json, planning/mods/openblocks.contract_b/donation_station.json

## Comments

### 2026-12-30T01:49:22Z · @test-smith

[test-smith] partial: flag and donation_station settled in both writer folders: shape, faces, tile_entity and attributes agree; scenarios split so each proof sits in one file; checks name no placeholder or broken step in my names. Partial: the openblocks dry-run stops on another writer's paintcan step, and three attributes have no scenario.
Files: planning/mods/openblocks.contract/flag.json, planning/mods/openblocks.contract_b/flag.json, planning/mods/openblocks.contract/donation_station.json, planning/mods/openblocks.contract_b/donation_station.json
TESTS: no Rust tests (contract-only ticket). cargo test -q mods/openblocks: 0 tests, ok. E2E: make e2e-mod MOD=openblocks DRY_RUN=1 FAILS before reaching flag or donation_station: 'scenario paint slot takes a full can or milk, refuses a half can; dye slot takes cyan dye: bad step insert ... openblocks:paintcan[custom_data={color:255,amount:30}]' (insert takes a plain item id; another writer's file, not mine). make e2e-gen MOD=openblocks ran and rewrote mods/openblocks/tests/e2e_actions.json (6 trigger_items, 36 stage_3_interactions); I did not check its draft entries. make contract-compare names no DIFFERS line for flag or donation_station. Checks: writer A check names no placeholder or broken step for my names; the only remaining lines are attributes covered by the other folder, the uncovered ones below, and a level note (check_b: donation_station needs a level-5 scenario, which writer A's file has). covers and attributes match features.json word for word in all four files (verified by script). DIFFERENCES DECIDED. FLAG shape: A [7.5,0,5.5,8.5,16,10.5] -> [7,0,3,9,16,13] (wall north/south, default facing=down). Java BlockFlag.java line 44 setupDimensionsFromCenter(0.5,0,0.5,0.0625,1,0.0625) and lines 67-73 (onSurface DOWN: half 0.0625 both; north/south wall: half depth 0.3125; east/west: half width 0.3125): half sizes, so 2/16 wide and 10/16 deep, x 7..9 z 3..13. Standing post 2/16 x 2/16 [7,0,7,9,16,9] and east/west wall [3,0,7,13,16,9] recorded in java text. FLAG faces: A all oak_planks -> side openblocks/textures/models/flagpole.png, front and back openblocks/textures/models/flag.png (TileEntityFlag renderer draws pole and cloth; ModelFlag). BlockFlag.java lines 132-134 registerIcons planks_oak sets only the block icon; kept as a fact in java text, the drawn faces are the flag textures, as decided. FLAG tile_entity TileEntityFlag and attributes list added to writer A (same key as writer B, same values). FLAG angle: onBlockPlacedBy (TileEntityFlag.java 65-74): player yaw only when orientation up() is DOWN; otherwise -BlockUtils.getRotationFromDirection(side.opposite()) (OpenModsLib BlockUtils 36-53: NORTH 0, SOUTH 180, UP 90, DOWN -90): clicked top 90, clicked north face -180. Writer B's floor scenario 'takes the player's yaw' was wrong and is removed (the top-face scenario with yaw -90 shows the yaw is not used). FLAG right click: TileEntityFlag.java 53-63: sneaking returns true; standing (down() DOWN) on server +10 and returns false (click falls through); wall returns true. Writer A's 'one click, sneaking does nothing' replaced by writer B's 10 then 20 with sneaking nothing; new wall-flag scenario (angle stays 0.0). FLAG colour: A's regex colorIndex\W+5\b can never match because SNBT writes 5b and there is no word boundary between 5 and b; replaced by [^0-9] in both colour scenarios. A's inventory-based air-click scenario (damage 0 expected in the inventory text) removed: the stack's damage 0 may be absent from the item data, so the check cannot be trusted; the 16-click wrap scenario checks the colour placed instead. FLAG ItemFlagBlock.java 15-21: sneaking with use on a block places nothing; air click adds 1 mod 16. FLAG placement: BlockFlag.java 94-116 checkBlock: facing=down refused; up accepts fence (Blocks.field_150422_aJ), standing flag below or solid below; neighbour change breaks and drops (lines 118-125). Writer A's 'three facings' scenario removed (duplicate of six facings). Writer B's over-air break removed (A's stone-removal scenario proves the same). Writer B's 15-click colour scenario and recipe removed (duplicates of 16-click wrap and A's recipe with mixed carpets). Writer A's photo replaced by writer B's region photo. DONATION faces: A blocks/donationstation.png -> models/piggy.png (the drawing is the ModelPiggy renderer, textures/models/piggy.png, per both files' java text); the block's icon textureName donationstation is kept as a fact in java text (BlockDonationStation.java has no icon code: it comes from the OpenBlock texture name). DONATION tile_entity and attributes added to writer A. DONATION shape: both files [3.2,4,3.2,12.8,13.6,12.8], matching BlockDonationStation.java line 11 (0.2,0.25,0.2 to 0.8,0.85,0.8). DONATION scenarios: writer B 'Donate click opens no web address' removed: no step can see a browser, so it proves nothing beyond the Donate button scenario. Writer A's porkchop-2 reload is the level-5 persistence scenario; writer A's slot screen scenario is level 3 (the check needs both). Writer B's duplicate slot and persistence scenarios removed; writer A's recipe and writer B's recipe were identical, kept once in A. The 'four directions' scenario renamed from 'default south' to 'south' (its state is written explicitly). UNTESTED (no scenario in either file): flag 'no collision; selection box ...' (no step reads a hit box or collision: reason, harness gap); donation 'no web address is opened...' (no step sees a browser, and the Donate click outcome is covered by the button scenario); donation 'the optional loot entry (loot/donationStation, default off)...' (needs the loot weights of Config.java 561-566 and the setting name in planning/mods/openblocks.parts/base.md, not read in this ticket). Flag 'the item list shows all 16' and 'creative tab with 16 colour items' are not testable by a step; their other parts are covered. Scratch: none written.

## Resolution

### 2026-12-30T01:53:02Z · @conductor

Landed in a388b768: contract-compare names no difference for flag and donation_station; the three attributes no step can measure (web address, optional loot entry, selection box) are named in the report and left to a person.
