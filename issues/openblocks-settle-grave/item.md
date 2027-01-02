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

# openblocks: settle contracts: grave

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
Covers: grave
Files: planning/mods/openblocks.contract/grave.json, planning/mods/openblocks.contract_b/grave.json

## Comments

### 2026-12-30T02:03:21Z · @test-smith

[test-smith] partial: Writer A's grave.json rewritten with the settled facts and 11 scenarios; writer B's grave.json NOT yet rewritten (token budget reached). Checks not run.
Files: planning/mods/openblocks.contract/grave.json
DONE in A: java/use text settled (same text to be used in B); keys tile_entity and attributes removed from B only (not yet done in B). A scenarios: wrench (east stays east), tile entity Items, 0.2 high, creeper blast (difficulty easy, mob_griefing, expects creeper gone), owner break (break step), username+onSoil after reload (level 5), message after reload (level 5), shovel robs once, destructive pass (spawnRange 0), requiresGraveInInv with two grave items, creative placer copy. Decisions: settings are graves.* (base.md settings table: graves/spawnRange, destructiveGraves, requiresGraveInInv, skeletonSpawnRate, specialActionFrequency = graveSpecialAction 0.03); B's death.* names are wrong. Gamerule names snake_case as the engine (openblocks.md line 1044 keep_inventory; steps page random_tick_speed): keep_inventory, do_immediate_respawn (ticket said doImmediateRespawn; not confirmed by any check), mob_griefing. Saved names: perishedUsername and onSoil are SyncMap field names (OpenModsLib SyncMap.writeToNBT:225-236, SyncableString.writeToNBT:42-44); Message is TileEntityGrave.func_145841_b:113; Items is GenericInventory.writeToNBT:148. Gamerule name openblocks:spawn_graves is in base.md:154 (decisions 13 and 16 do not cover it). Java: PlayerDeathHandler onPlayerDrops:113 gamerule keepInventory and openblocks:spawn_graves; tryConsumeGrave:167-194; ctor posX floor 243-254; findLocation 342-358 size=graveSpawnRange/2, y clamp 343, band check 348; POLITE/BRUTAL 67-78; SearchOrder 431-455; trySpawnGrave base dirt 331-333; TileEntityGrave onBlockActivated 151-167, robGrave 169-190, ohNoes 192-199, tick 49-67, onBlockPlacedBy 90-106. Port band -58..313 taken from the features text (grave_search 2248); Java is 6..249. Death heights: plot dy = world y - 100 (assumes the player's start is world 100). Creeper scenario needs difficulty easy (peaceful removes hostile mobs). Death scenarios need gamemode survival, do_immediate_respawn, and a tp back to plot (0.5,0,-1.5 = tp [0,0,-2]) before any radius check. Steps: tp adds 0.5 so tp [0,0,-1.5] was wrong. Setblock before tp for stone-cell scenarios, because the feet cell is the search centre. Not tested: bat half of the skeleton/bat roll (rests on bat spawn rules nobody read, dropped by the ticket's rule); rain, thunder and the grave.rob sound (a person's check); hardness, resistance, step sound and ground material (no step measures them; shape key by harness); creative tab; the search cube size 5 (only nearest-cell order is measured); keyword 'synced' (client only); world-load rule set (needs a world load). Assumption: world y -58 and -59 are air under the plot (void); not verified. Outline is missing nothing for grave except the duplicate text of grave_search 2242 (old 6..249 text, superseded by 2248).

### 2026-12-30T02:08:00Z · @test-smith

[test-smith] done: grave settled: file B rewritten to 19 scenarios on the settled java/use text; file A given three small fixes (duplicate covers entry, kill @a and wait 10 in two death scenarios). Both files agree; the three checks name nothing for grave beyond content-author lines covered by file A.
Files: planning/mods/openblocks.contract_b/grave.json, planning/mods/openblocks.contract/grave.json
TESTS: no test code written (test-writer mode). E2E: not run (builder and e2e targets excluded by the ticket). Checks: check_steps grave prints 30 scenarios (A 11 + B 19); check_b grave names only content-author lines, all covered by file A (bounds 0.2 high, drops no block item, canEntityDestroy, tile entity inventory, shovel damage); contract-compare names no grave DIFFERS. Keys tile_entity and attributes dropped from B; settings use graves.* names (graves.requiresGraveInInv, graves.skeletonSpawnRate, graves.specialActionFrequency); gamerule names as the steps page (immediate_respawn, keep_inventory, openblocks:spawn_graves), not doImmediateRespawn. Every death: gamemode survival, immediate_respawn, kill @s, wait 40, tp [0,0,-2] before checks; stone cells and the 11-cube fill are set before the tp. Below-limit scenario uses plot y -170 (world -70), grave at plot -158 (world -58), dirt at -159, both removed at its end; kill follows the move in the next step. Covered only by file A (not repeated in B by design): bounds and 0.2 height, owner break, wither, shovel robbery, reload of a death grave, creative 36-stack copy. Bat half of the skeleton roll dropped from scenarios. Not testable by any step: rain and thunder and the openblocks:grave.rob sound (a person checks by ear); hardness 1.0, resistance 2000, stone step sound and ground material (no step reads them; shape key by the harness); creative tab tabOpenBlocks; the lean and exact drawing offsets (only a photo diff); the search order beyond the nearest free cell; the keyword synced (client only); world-load rules. Assumptions not verified in a game: world y -58 and -59 are air under the plot; the 11-cube fill reaches outside the plot (x and z -5..5), so the neighbouring plot must be empty; a command step runs as the player for kill @s; hold accepts an item with custom_name='Bob' (check_steps passes it, the game decides).

## Resolution

### 2026-12-30T02:08:01Z · @conductor

grave settled: file B rewritten to 19 scenarios on the settled java/use text; file A given three small fixes (duplicate covers entry, kill @a and wait 10 in two death scenarios). Both files agree; the
