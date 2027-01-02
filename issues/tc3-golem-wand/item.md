---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
- needs-split
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: a golem's hat gives no health when loaded, and the wand does not pick golems up

Played in the game (scenarios "wand of the apprentice turns golems into items ..." and "wand_of_the_apprentice B: a ... with core .. and a top hat becomes its item ..." in `planning/mods/thaumrust_3.contract/wand_of_the_apprentice.json`):

1. `summon thaumrust_3:straw_golem ~ ~ ~ {GolemType:1s,Decoration:"H"}` loads the decoration (it is in the saved data), but max health stays 8 instead of 13 (`iron_golem_guardian`: 40 instead of 50). What core and accessories change (health, speed, armour, ...) must be applied when a golem is loaded or summoned with them, not only when they are put on. Look at what the original computes from decoration (`make java-outline DIR=assets/decompiled/Thaumcraft`, `EntityGolemBase` and its `setup`/health methods).
2. A right-click on a golem with a wand (of the Apprentice, with 20 vis) does nothing. In the original the golem becomes its item, keeping core and accessories, and placing the item gives them back (`EntityGolemBase` interact, `ItemGolemPlacer`). The contract scenario shows what is expected: no vis is used, the item drops, the golem is gone. Check first whether the code exists and is not wired (a right-click hook on entities), or the click is taken by something else (the golem's own screen).

Hook files: `mods/thaumrust_3/hooks/src/glue/entities/golems/`. The core and accessory numbers are in `mods/thaumrust_3/src/golems/`.

Acceptance: tests for both; `cargo test --locked` in `mods/thaumrust_3/hooks` passes.

## Comments

### 2026-12-28T19:22:38Z · @hook-engineer

[hook-engineer] partial: Hat health fixed and seen in the game (13 for a straw golem summoned with Decoration H). The wand still does not pick up the straw golem in the scenario: that click never reaches the mod. No tests written, no gates run, one debug line of mine is still in body.rs.
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/body.rs
STATUS: blocked by the token budget (partial).

HOOKS: general_entity_tick -> body::look/save -> set_attributes writes max health, speed, armour and (guardian) attack damage from core and accessories. item_interact_mob -> casting_wand Service -> take_golem (existed and is wired, unchanged).

PART 1, HAT: FIXED. LivingRef::attribute_base returned None for the golems in the game (logged for max_health, movement_speed and armor on straw and stone), and set_attributes only wrote when it was Some, so nothing was ever written. It now writes when the base is None too (is_none_or). In my second run, scenario 'wand of the apprentice turns golems into items ...', both max_health reads gave 13.0. Speed, armour and the guardian's 50 use the same write but were NOT read back in the game.

PART 2, WAND: NOT FIXED, cause not known. In the same scenario the wand does turn the stone golem into its item. For the straw golem, a log line at the top of golems::interact shows no entity_interact at all, on client or server, while the stone golem's click shows on both. So the click is lost before the mod's code; the golem's screen does not take it. Differences between the two clicks in the scenario, none tested: the straw click follows directly after the command 'thaumrust_3 vis @s 20' with no wait (the stone one has wait 5); it is the first click of the scenario; the straw golem was summoned with GolemType and Decoration. Scenario B for the straw golem (wait 2 after its vis command) was not played by me: --only splits names at commas, so it did not match. A regex run was refused by the budget: py -3 scripts/qa/try.py thaumrust_3 golemwand "becomes its item|turns golems into items" --build <newest folder of target/e2e/bin>. That run is the next step: it shows whether any straw golem is ever picked up. Do not change the contract scenario on the timing guess alone.

LEFT TO DO: (a) delete the line log::warn!("DBGG interact ...") in body.rs, function interact: it is mine, the hooks refused the edit. (b) find and fix the lost straw click. (c) tests for both parts: none written. set_attributes needs a host; the pure choice (write when the base is None or differs) can be a small function with a unit test. (d) cargo fmt, clippy, cargo test --locked in mods/thaumrust_3/hooks, make check-mods, make agent-gate.

NOT MINE: lines marked TRACE appeared in body.rs (save, set_attributes, look) and casting_wand.rs (item_interact_mob) while I worked, and another run of the same scenario was made at 14:21:02. Someone else is debugging the same code; I left their lines. They log as errors on golem ticks and must go before release. My own temporary lines in casting_wand.rs are removed.

GAPS: horizon attribute_base, see follow_ups.

CHECK: make check-mods MOD=thaumrust_3 NOT RUN; make agent-gate NOT RUN; cargo test NOT RUN. The hooks did compile in the harness build. My raw run output is target/fleet/progress/tc3-golem-wand.run.txt.

### 2026-12-28T20:12:10Z · @hook-engineer

[hook-engineer] partial: Hat health fixed and seen in the game (straw golem 13, summoned and after a reload). The wand code is wired and picked up a plain stone golem in the game; the failing wand scenarios click from beyond the 3-block survival reach, so a golem WITH core and hat being picked up has not been seen yet. Needs the test-smith to move the player, then a replay.
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/body.rs, mods/thaumrust_3/hooks/src/glue/items/casting_wand.rs
STATUS: partial (code done, one behaviour not yet seen in the game).

HOOKS:
- general_entity_tick -> body::look/save -> set_attributes: writes max health, speed, armour and (guardian) attack damage from core and accessories. It skipped the write whenever attribute_base was None, which it was for every golem logged. Now decided by must_set(). The is_none_or fix was first made by the earlier agent on this bead; I moved it into a function and tested it.
- item_interact_mob -> casting_wand Service -> take_golem: existed and is wired. Changed: it reads body::current (a fresh look at the saved keys) instead of the last ticked state, so a click just after a /summon or /data merge gets the right core and accessories.

SEEN IN THE GAME: scenario 'wand of the apprentice turns golems into items ...': $hat == 13 passes; the stone golem becomes stone_golem_worker. straw_golem 'keeps home, intelligence core and Top Hat over a chunk reload [b]' passes, health 13.
NOT SEEN: the guardian's 50; speed and armour values; the wand picking up a golem with core and hat, and placing it again.

WHY THE STRAW CLICK IS LOST: distance, inferred from the recorded positions (nothing logs the pick itself). Eye to the golem's box, survival, reach 3: straw golem in scenario 1, player z 1022.5, about 3.14: no hook called on client or server. Stone golem in the same scenario, player z 1023.0, about 2.69: works. Both B scenarios: the golem stands on a block 4 blocks away, about 3.8: the top hat's click and the wand's both do nothing. Control: hat, fez and cookie clicks on a straw golem from z 1023.0 land in the reload scenario. One click does not fit cleanly: the hat in 'straw_golem killed after a harvest ...' from z 1023.0 was not used up; not looked into.

TESTS: new a_golem_summoned_with_a_hat_gets_its_health and a_base_the_engine_cannot_read_is_written. For the wand I added none: existing tests cover that a golem lets a casting wand through (a_click_fits_feeds_or_opens) and that core and accessories read back from the item (a_placers_data_reads_back_and_a_plain_one_has_none); take_golem itself needs a host.

CLEANUP: all TRACE and DBGG lines are gone (the TRACE lines were mine), so the earlier report's follow_up about TRACE lines is settled. Its follow_ups on zombies.rs rage() and on horizon attribute_base still stand and are not repeated here.

GAPS: horizon attribute_base, already in the earlier report.

CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked in hooks pass. scripts/qa/try.py hung twice at 'Selecting global world spawn' and played nothing; make e2e-mod worked. Logs: target/fleet/gw_play1.log to gw_play4.log.

### 2026-12-28T20:12:10Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-28T20:13:06Z · @conductor

Code done (hat health written, wand reads current keys; gate passes); its scenarios clicked from 3.1-3.8 blocks, past the survival reach of 3: moved nearer, replay follows.
