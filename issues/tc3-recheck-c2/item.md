---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:test-smith
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: recheck: trees, mound, hilltop, tower, wizard, golem drops, config

# thaumrust_3: recheck: trees, mound, hilltop, tower, wizard, golem drops, config

A review only: change no file of the port. Write each finding to target/fleet/progress/<this ticket>.md when you make it. One context holds about ten classes: compare those a player meets first.

Recheck mode, over one part of the finished port (not a diff). Everything here has unit tests and has passed its contract scenarios in the

game, so do not repeat those: look for what a scenario would not notice. For each feature in the area take the original's method

(`make java-outline CLASS=`, `java-show MEMBER=`; never whole classes) and hold our Rust beside it, line by line for constants, order,

conditions and random ranges. Known kinds of fault found late in this port:

- something right on the server but wrong on the player's screen (a client's copy that moves, turns or is lit differently; an old picture name);

- an effect across dimensions or in unloaded chunks;

- a value lost on /summon or on a save and reload;

- behaviour nobody wrote a scenario for: other mobs than the player using it, dispensers, creative mode, survival costs, sounds, particles, tooltips,

  config options, what happens when a block is replaced or its chunk unloads.



Left out by the person's decision, not findings: Flying Carpet, Rod of the Nine Hells, own art. Deferred features are named in the spec.

Never report a difference you did not see in both sources: give both places (Java method:line, our file:line), what a player would notice, and how sure

you are. Report at most the 15 that matter most; rank them.



Area: the shapes of greatwood, silverwood, mound, hilltop stones and wizard tower and what their chests and spawners hold; the wizard's look and restocking; golem drops, the items golems turn into and back; the client side of special items, following items and falling goo; every config option's default and effect.

Acceptance
- [ ] The report lists what was compared and what was not.
- [ ] Findings with both places, ranked.

owns: (nothing: read only)

## Comments

### 2026-12-29T08:12:59Z · @test-smith

[test-smith] partial: Read-only recheck, about two thirds done: 2 findings (a golem picked up with the wand loses its load; the wizard never restocks). Stopped at the context limit; the three checks were not run.
STATUS: partial (context limit of 200k reached). TESTS: 0 added; cargo test NOT run. E2E: e2e-gen and the dry run NOT run. No file of the port was changed.

FINDINGS, ranked
1. A golem picked up with a casting wand loses what it carries and holds. Java: ItemWandCasting:126-128 drops the placer and calls the golem's x(); EntityGolemBase#x:371-383 drops its inventory and carried stack there. Ours: hooks/src/glue/items/casting_wand.rs:483-503 (take_golem) drops only the placer and calls golem.discard; the load is dropped only from living_drops (entities/golems/body.rs:869-902). A player sees the carried items vanish. Fairly sure: read in both sources, but not tried in the game, and I did not check whether another hook drops the load on removal.
2. The wizard never restocks. Ours: worldgen/villager.rs:37-50 gives him no work block; the engine restocks only at the villager's own job site (horizon-client mobs/villager/lobotomy.rs:320-331, mobs/villager_brain.rs:1880); no code of the mod does it, though src/worldgen/wizard_trades.rs:7-8 says 7 uses 'before he restocks'. A player sees every offer sold out for good after 7 uses. Sure about our side from the code. The original side (VillageManager:10-21 only fills the list) is the vanilla 1.4.7 villager, which is not in the archive: that he refills is from memory, not read.

NOT A FINDING, FOR A DECISION: he gets one offer for each of 5 levels at 1 experience a trade (villager.rs:16-19,136-165), so he holds at most 5 of the 9 kinds. VillageManager:10-21 offers all of them to the vanilla villager; how he unlocks them is vanilla code that is not in the archive.

COMPARED, NO DIFFERENCE FOUND: WorldGenGreatwoodTrees and WorldGenSilverwoodTrees (src/worldgen/tree_shape.rs, silverwood.rs); WorldGenHilltopStones (src/worldgen/hilltop.rs and its glue); WorldGenMound site check, chances and node (glue/worldgen/mound.rs); ComponentWizardTower:87-98 foundation, clearing, stair, wizard (tower.rs); VillageManager's trade list (wizard_trades.rs); EntitySpecialItem, EntityFollowingItem, RenderSpecialItem, RenderFollowingItem (special_items.rs: tick, drawing, save keys); EntityFallingFluxGoo (falling_goo.rs, not its renderer's numbers); ItemGolemPlacer placing (use_items.rs); golem drops on death; EventHandler:176-191 regeneration (regen.rs); the option names and values read from the file (Config:389-455 against src/config.rs:1-300, not the defaults table after line 300); display_aspects (only that it is used in screens); the cheat sheet option. RenderWizard is not registered in the original, so the plain villager body is right; the skin itself was not compared, only its test read.

NOT COMPARED: the three chest loot files; the Java of the mound's and tower's blocks against the templates; mound chest and spawner contents in the template; the spawn files against Config:767-788; the config defaults table; hardness and drops with allow_warded_stone off (seen, constants not checked); golem_chest_interact in each golem job; node_rarity and special_node_rarity in use; the research chances in use; portablehole_blacklist; remove_aura_nodes; worldgen/queue.rs; silverwood glue; sapling growth and leaf decay; golem renderer; placer names and tooltip text.

UNTESTED: no test covers either finding as far as I read; I did not search all tests.

### 2026-12-29T08:17:31Z · @test-smith

[test-smith] done: Read-only recheck finished: 3 findings (a golem picked up with the wand loses its load; the wizard never restocks; angry zombies spawn in more biomes than the original's list). Mound, tower, chests, trees and config options match, apart from what is listed as not compared. The three checks pass.
STATUS: done. TESTS: 0 added (review only); cargo test: all pass (1050 in the largest binary, 1 ignored). E2E: e2e-gen added nothing and left e2e_actions.json unchanged; dry run pass. No file of the port was changed. Nothing here was tried in the running game.

FINDINGS, ranked
1. A golem picked up with a casting wand loses what it carries and holds. Java: ItemWandCasting:126-128 drops the placer, then calls the golem's x(); EntityGolemBase#x:371-383 drops its inventory and its carried stack there. Ours: hooks/src/glue/items/casting_wand.rs:483-503 (take_golem) drops only the placer, then golem.discard. The load is dropped only in living_drops (entities/golems/body.rs:869). The earlier open point is settled: the removal hook does not drop it either (lib.rs:436-450; body.rs:752-756 only forgets its notes). A player sees the golem's items vanish. Sure, from both sources.
2. The wizard never restocks. Ours: hooks/src/glue/worldgen/villager.rs:42-53 gives him no work block; the engine restocks only at the villager's own job site (horizon-client mobs/villager/lobotomy.rs:315-331, mobs/villager_brain.rs:1880), and no code of the mod was found that does it, though src/worldgen/wizard_trades.rs:7-8 says 7 uses 'before he restocks'. A player sees each offer sold out for good after 7 uses. Sure about our side. The original's side is the vanilla 1.4.7 villager, not in the archive: that he refills is from memory.
3. Angry zombies spawn in more biomes than the original lists. Java: Config:767-782 uses WorldType's base12Biomes plus the Extrabiomes ones. Ours: content/data/thaumrust_3/neoforge/biome_modifier/spawn_angry_zombie.json is every overworld biome but mushroom_fields; the spec (Mobs and spawns) also says the 12 base biomes. A player meets them in places such as oceans, rivers and snowy plains. Sure that the two rules differ. Not sure which biomes are in the list (vanilla code, from memory), nor whether the wider list was chosen on purpose for today's biomes.

NOT A FINDING, FOR A DECISION: the wizard gets one offer for each of 5 levels at 1 experience a trade (villager.rs), so he holds at most 5 kinds of offer; VillageManager:10-21 hands the whole list to the vanilla villager, whose way of unlocking them is not in the archive.

COMPARED IN THIS RUN, NO DIFFERENCE: burial mound, all 2446 blocks replayed from WorldGenMound:46-2556 against burial_mound.nbt by a script, with its 3 chests' tables and 2 spawners (skeleton, zombie); wizard_tower.nbt and its chest table against ComponentWizardTower:10-98; the 1 in 20 and 1 in 10 elemental tool chances of the mound and hilltop tables; all option defaults and comments (Config:390-455); node_rarity, special_node_rarity, node height, type and totems (ThaumcraftWorldGenerator:37-124); worldgen/queue.rs; remove_aura_nodes; portablehole_blacklist; golem_chest_interact where a golem uses a container; allow_warded_stone off (hardness, drops, wand, coming back); base_exp_chance in crucible crafting; sapling light, soil, odds and silverwood cost (BlockCustomPlant:43-93); leaf drops, decay entry point, drips and sparkle (BlockMagicalLeaves:94-205); golem placer names, tooltip source, refusals and fence height (ItemGolemPlacer:41-207); golem core and accessory names; the held item of a golem (RenderGolemBase:76-187); rarity colours of items against every 'return vb.' in the Java.
COMPARED BY THE EARLIER RUN, NO DIFFERENCE: greatwood and silverwood shapes, hilltop stones, mound site check and node, tower foundation, stair and wizard, trade list, special and following items and their renderers, falling flux goo's behaviour, golem drops on death, regeneration, cheat sheet. RenderWizard is not registered in the original, so the plain villager body is right.

NOT COMPARED: the wizard's skin pixels; the renderer numbers of falling goo; golem model cubes and swing angles against ModelGolem and ModelGolemAdvanced; weights in inject/temple, corridor, stronghold_library and blacksmith tables; the roll counts of the vanilla chests (vanilla code, not in the archive), so the inject and dungeon totals are unconfirmed; the desert tower's block swaps (the vanilla part is not in the archive); base_safe and base_thorough chances past the point where they are read; backup_interval and backup_files, which Config:396-401 has and our option table does not (the spec's Config file section leaves them out).

UNTESTED: none of the 3 findings has a test that I read; I did not search all tests.

## Resolution

### 2026-12-29T08:17:31Z · @conductor

Read-only recheck finished: 3 findings (a golem picked up with the wand loses its load; the wizard never restocks; angry zombies spawn in more biomes than the original's list). Mound, tower, chests, t
