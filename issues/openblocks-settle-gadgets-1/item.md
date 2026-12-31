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

# openblocks: settle contracts: slimalyzer, pedometer

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 9 to 17 in planning/mods/openblocks.groups.md win.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: slimalyzer, pedometer
Files: planning/mods/openblocks.contract/slimalyzer.json, planning/mods/openblocks.contract_b/slimalyzer.json, planning/mods/openblocks.contract/pedometer.json, planning/mods/openblocks.contract_b/pedometer.json

## Comments

### 2026-12-30T01:11:02Z · @test-smith

[test-smith] done: Settled slimalyzer and pedometer in both writer folders: identical facts (sprite, use, java, untested), scenarios split once per attribute; contract-compare names no DIFFERS for either; check_b and writer A's check name only attributes the other folder covers, plus the level-2 file rule in B (A holds the level-2 scenarios).
Files: planning/mods/openblocks.contract/slimalyzer.json, planning/mods/openblocks.contract_b/slimalyzer.json, planning/mods/openblocks.contract/pedometer.json, planning/mods/openblocks.contract_b/pedometer.json
STATUS: done. TESTS: not run (the user said build nothing and run no e2e target; cargo test and make e2e-gen/e2e-mod DRY_RUN were skipped for that reason). E2E: not run. UNTESTED: slimalyzer 'L3: damage goes 0 to 1 plays openblocks:slimalyzer.signal at the holder, not on the way back' (sound: no sound step; named in use); slimalyzer 'L3: no holder sets damage 0' (func_77663_a entity==null branch, decompiled ItemSlimalyzer lines 46-48: no player's inventory tick reaches it, no step can place a stack in another holder); slimalyzer 'registered ... two icons (off for damage 0, on otherwise)' is covered for registration and tab only: the two icons (func_77617_a line 34) are not tested because the server rewrites damage every tick, so no step can hold a fixed damage; pedometer 'L3: the server plays openblocks:pedometer.use ...' (sound, and the chat-only half: no step reads another player's chat). DECISIONS 9-17 (groups.md): none touches these two items; nothing applied. DIFFERENCES SETTLED (Java line that decided each): (1) sprite: both files now use the texture path form openblocks/textures/items/<name>.png, not the registry id form (ItemSlimalyzer func_94581_a lines 28-29 and ItemPedometer lines 33-34 register the ids; the path is the texture). (2) tab: 'tab' is not a key the schema has; moved into java text as 'creative tab OpenBlocks' (ItemSlimalyzer ctor line 22, ItemPedometer ctor line 27). (3) max stack: slimalyzer 64 (ctor sets no stack size, default), pedometer 1 (ctor line 26 setMaxStackSize 1). (4) use text, both now identical: slimalyzer has no right-click override (outline lists 4 methods only), so 'right-click does nothing'; its state per inventory tick and the 0-to-1 sound on the holder (func_77663_a lines 41-45). Pedometer: func_77659_a lines 41-60 (sneak resets and sends Tracking reset, not running starts and sends Tracking started, running prints the data; server plays the sound at the player line 56). (5) pedometer untested: now in both files identically. (6) slimalyzer chunk rule: func_77663_a line 42, chunk.func_76617_a(987234911L).nextInt(10)==0 gives 1 else 0; the seed is the world's and unknown, so the check is statistical. A's single-chunk scenario only checked damage<=1 (cannot fail): removed. B's 60-chunk scenario summed whole inventory replies (not numbers) and had P(no chunk on) 0.9^60 = 0.2%: replaced by seventy chunks (0.9^70 = 0.06%) with regex saves, sum between 1 and 30 (mean 7). B's two-stack test compared two whole inventory replies: replaced by two stacks via command item replace entity @s hotbar.0 and hotbar.8 and one regex accepting both 0 or both 1. (7) recipes: verified in Config.java lines 711-714 (igi / isi / iri with ingotIron, paneGlass, slimeball, dustRedstone) and Config.java 814-817 (www / rcr / www with plankWood, dustRedstone and Items.field_151113_aN = clock). Both written as one vanilla crafter over a chest, row by row, per the steps page; the slot-clicking and insert forms were dropped (not steps). Scenario kept at level 5 with reload_chunk and expect_container. (8) positions: tp y 1 would leave the player in the air (the plot's floor top is y 0, steps page 'The plot'), so the tracking scenarios stand at tp [2,0,2]; the start point is therefore '2.5 0.0 2.5' (A's regex '2\.5 1\.0 2\.5' was wrong: PedometerHandler getEntityPosition, line 14, uses the feet y). (9) pedometer messages: 'Tracking started' and 'Tracking reset' are the lang strings (en_US.lang openblocks.misc.pedometer.tracking_started / tracking_reset). Distances: DistanceUnit.M format '%.0f %s' gives '3 m' and '20 m' (openmods Units.java line 5); speed '%.2f m/tick' (line 25); total time '%d ticks' (lang). A 20-block walk and a 6-block walk need the plot widened: scenario key area [30, 6]. (10) steps: 'use' (B) replaced by use_item true (the steps page's own example); sneak 'key sneak' and 'release_sneak' replaced by the page's shift down/up pattern; 'key w seconds 1' replaced by key w action down, wait, action up; give followed by hold (A's slimalyzer level-3 scenario, which gave two) removed. (11) icon: the photo test of 'icon is moving' is kept (A): getIcon (ItemPedometer lines 89-93) reads the player's motion, and the steps page has photo and expect_photo, so B's untested claim that no step reads the icon is wrong and the test is covered. (12) pedometer data lines: the state is updated only by the client's tick for slot < 9 (func_77663_a line 84, PedometerHandler lines 39-47), so the hotbar scenario is the L4 proof. (13) level-2: writer B's file has no level-2 scenario for either name (check_b: 'needs a level-2 scenario (item use)'); the level-2 scenarios (right-click in the air for both) are in writer A's file, so one file holds each attribute once as required. Not a scenario problem of this file alone; the conductor may want the level-2 rule read per mod. STEPS USED THAT THE PAGE DOES NOT DOCUMENT (harness question, not follow-ups): 'use_item' as a bool, 'key' with action down/up (the page's sneak example only), 'reload_chunk', 'command' with item replace entity, 'area' as a scenario key, 'expect_photo' region. The checks accept them. Scratch generator: target/fleet/scratch/openblocks-settle-gadgets-1/gen_slim_b.py.

## Resolution

### 2026-12-30T01:11:02Z · @conductor

Settled slimalyzer and pedometer in both writer folders: identical facts (sprite, use, java, untested), scenarios split once per attribute; contract-compare names no DIFFERS for either; check_b and wr
