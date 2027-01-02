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

# openblocks: settle contracts: heal, spongeonastick, sponge

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 9 to 17 in planning/mods/openblocks.groups.md win.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: heal, spongeonastick, sponge
Files: planning/mods/openblocks.contract/heal.json, planning/mods/openblocks.contract_b/heal.json, planning/mods/openblocks.contract/spongeonastick.json, planning/mods/openblocks.contract_b/spongeonastick.json, planning/mods/openblocks.contract/sponge.json, planning/mods/openblocks.contract_b/sponge.json

## Comments

### 2026-12-30T01:13:09Z · @test-smith

[test-smith] done: Settled heal, spongeonastick and sponge in both contract folders: one hardness, one tile entity text, one use text, one not_vanilla, duplicates removed (each scenario kept once, in the file that proves it stronger), regex and expect_block fixes. contract-compare names no DIFFERS for these names; attributes with no file covering them: heal 'no recipe (creative only)' only.
Files: planning/mods/openblocks.contract/heal.json, planning/mods/openblocks.contract_b/heal.json, planning/mods/openblocks.contract/spongeonastick.json, planning/mods/openblocks.contract_b/spongeonastick.json, planning/mods/openblocks.contract/sponge.json, planning/mods/openblocks.contract_b/sponge.json
TESTS: 0 added; 19 scenarios kept across both files (heal 3: A 1, B 2; sponge 7: A 2, B 5; spongeonastick 9: A 7, B 2); static checks name no failure of this file; cargo test not run (this ticket says build nothing). E2E: not run (ticket says no e2e target; make e2e-gen and e2e-mod DRY_RUN not run). Checks run: make contract-compare MOD=openblocks (no DIFFERS left for the three names); make contract-check MOD=openblocks VERBOSE=1 and py -3 target/fleet/check_b.py heal spongeonastick sponge: only coverage lines that the other file supplies, plus missing-in-port. Writer A's file of spongeonastick needs a level-2 item-use scenario: B2 in the B folder is it (named as a per-file coverage line, not a fault). Decisions used: 13 (hardness 1.0), 16 (block states: heal and sponge have facing none, so no state in setblock), 5 (sponge.spongeStickRange own key). The rest of 1-18 does not touch these names.

DIFFERENCES AND DECISIONS

heal
- hardness: A 1.0, B none. Settled 1.0 in both. BlockHeal.java:8-10 sets only the material, no setHardness; decision 13 gives 1.0.
- tile_entity: A key, B none. Removed the key (the outline holds tile_entity) and put TileEntityHealBlock into java in both: 'BlockHeal (tile entity TileEntityHealBlock)'. Blocks.java:465 registers heal with tileEntity = TileEntityHealBlock.class.
- Placement scenario: A's kept (fire above it, 200 ticks, the block stays; the 'does not burn' part is tested). B's deleted: same proof, weaker regex. A's regex is now 'openblocks:heal[^a-z]' because a regex without a bracket is not counted by expect_block.
- Regeneration: A had two (>=4 inside; <=2 outside). Both deleted. B's combined scenario kept: exactly +5 inside in 100 ticks and exactly 0 outside. TileEntityHealBlock.java:22-28: every 20 ticks (getTicks % 20 == 0), each non-creative player in x..x+1, y..y+2, z..z+1 gets regeneration amp 10 duration 1 and saturation amp 0 (potion id 23). Regeneration at amp 10 heals 1 each pulse, so 5 pulses in 100 ticks.
- Creative: B's no-regen scenario kept (TileEntityHealBlock.java:24, the creative check).
- B's no-recipe scenario (nine stones in a crafter) deleted as the ticket says: it cannot fail for a real missing recipe. The attribute 'no recipe (creative only)' has no scenario in either file; reason: a step cannot prove absence of an unknown recipe.

sponge
- hardness: A 0.0, B none. Settled 1.0 in both (decision 13). BlockSponge.java:20-25 sets material, sound, random tick and harvest level, no setHardness.
- A's 'group' and top-level 'attributes' removed: not contract keys; the outline (openblocks.features.json, the sponge entry) holds the group and the attributes.
- not_vanilla: A only; kept in both (the name is vanilla's). Config.java:466 is the shapeless recipe: one sponge from white wool and slimeball, which is the reason text.
- java: A's long text kept in both, with two corrections: hardness is OpenBlock's 1.0 (decision 13), and the sound phrase is 'its own step sound' (I could not verify the field name for cloth).
- Scenarios kept: A 'clears water in its 7x7x7 cube and not outside it' (range only; the L4 text came out of its covers, B's corner scenario covers it at level 4); A 'lava in the cube turns the sponge into fire' (also checks the sponge is gone and the lava is gone; BlockSponge.java:70-72, 76-86); B 'sponge is a full cube that an axe mines and drops' (placement, axe break and drop, BlockSponge.java:24); B 'corner at distance 3 on every axis' (level 4; loops -range..range at BlockSponge.java:57-59); B 'scheduled tick 100 to 104' (checks at 90 and 110, a second cycle at 195 and 215; BlockSponge.java:50 and 93); B 'random tick' (stone walls so that only the sponge can clear the water); B 'neighbour update' (the sponge and the stone stay; BlockSponge.java:27-29).
- Deleted: A's full-cube placement (B's stronger); A's scheduled tick (B's checks more); A's random tick (B's walled); A's neighbour (B's also checks sponge and stone); B's range (A's covers 3 axes and the outside cells); B's lava (A's checks more). Titles unique.
- spongeRange default 3: Config.java:284. Setting: sponge.spongeRange (base.md row 126).

spongeonastick
- use: A's and B's texts differed. Settled on B's text in both (it names spongeStickRange and the air/block distinction): ItemSpongeOnAStick.java:21-24 (use on block, the clicked cell), 26-29 (air, player cell), 36-38 (Config.spongeStickRange, Config.java:287, default 3), 55-57 (lava destroys: stack.count = 0, player.setFire(6) = 120 ticks).
- Level 1: A's stacking scenario kept (3 given, 3 items, count 1 per stack); B's single-give deleted as weaker.
- Durability default 256: A's kept with B's regex (max damage with optional underscore, and a word boundary); B's deleted. Config.java:281 spongeMaxDamage = 256; ItemSpongeOnAStick.java:17-18.
- A's 'right-clicking one liquid' deleted: covers were empty and it duplicates the level-2 scenario that B keeps.
- Level 2 item use: B's 'one soak in the air loses one use of durability' kept (the only level-2 scenario in either file). Java: ItemSpongeOnAStick.java:62 (stores the new damage).
- A's block soak (3 water inside, 1 outside, damage 3) kept; its covers now list both attribute texts. A's air soak kept; covers both texts; use_item changed from true to 0.5 seconds (harness.md line 87: use_item takes seconds). A's air soak tp to 0 1 0: cube centre (int) is (0, 1, 0), and the expected cells still lie inside/outside (checked).
- B's use-on-block (distance 3 and 4) deleted: A's block soak tests both, plus damage 3. B's use-count scenario deleted: A's limit scenario is stronger (first soak keeps the stick at damage 1, second destroys it; the setting is put back at scenario end, harness.md line 82). ItemSpongeOnAStick.java:45-47 (limit), 59-63 (destroyed at the limit).
- Lava: B's kept (fire at 100 to 120 ticks, 6 s); A's deleted (same proof, weaker upper bound).
- Recipe: A's shaped recipe kept and A's near-miss negative kept (the sponge in the top middle, sticks in the middle and bottom-right); B's identical recipe deleted. Config.java:808-810 pattern ' s ', ' w ', ' w '.
- Regex fixes: '\"damage\": 3' style (property next to its value) replaced by 'damage[^0-9]+3' with a word boundary; the same for 'count'. expect_block plain 'air' and 'water' replaced by 'air[^a-z]' and 'water[^a-z]' (a regex without a bracket is not counted).
- Settings: sponge.spongeStickRange (base.md row 127; decision 5) and sponge.spongeStickUseCount (base.md row 125, maps to Config.spongeMaxDamage). Not reset in the scenario: harness.md line 82 puts settings back at the scenario end.

UNTESTED (attribute text, part or whole, no file tests it)
- heal 'registered, default item block, not replaced by leaves, not flammable': the 'not replaced by leaves' part has no step (no leaves are placed); the rest is tested by A's placement scenario. Covered.
- heal 'every 20 world ticks ... saturation (1 tick, amplifier 0)': the saturation part has no step to read food saturation; the regeneration part is tested. Covered by its testable part.
- heal 'no recipe (creative only)': not tested in either file; see the note above.
- sponge 'neighbour update clears liquid only and schedules nothing': the 'schedules nothing' part has no step; the clear part is tested.
- spongeonastick 'registered, stack size 1, creative tab': the creative tab has no step; stack size is tested.

OTHER OBSERVATIONS (no follow-up: the port keeps the original)
- ItemSpongeOnAStick.java:45-46: the limit break exits only the z loop, so once the limit is reached liquid in other (x, y) rows still goes, one per row; the stack is still destroyed at the limit. The contract states what the scenarios test and does not assert the over-soak; the builder keeps the original's loop unless the policy says otherwise.
- The Java for sponge and the stick was read with make java-show (BlockHeal, TileEntityHealBlock, BlockSponge, ItemSpongeOnAStick) and make java-find (Config values and recipes). Nothing from the other writer's folders was read beyond these three names' own files, which the ticket allows; no other name was opened.

## Resolution

### 2026-12-30T01:13:09Z · @conductor

Settled heal, spongeonastick and sponge in both contract folders: one hardness, one tile entity text, one use text, one not_vanilla, duplicates removed (each scenario kept once, in the file that prove
