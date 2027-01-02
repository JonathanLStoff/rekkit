---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: blocks that did not place, stay or break in the first run

From the first full pass over every block in the game (2026-12-28; all of it in target/mound/firstrun2-summary.json, search it for one block). Decide each from the Java first
(`make java-show`); if the original does the same, it is no fault: say so in the report and name the contract line that expects otherwise.
1. arcane_alembic and arcane_bellows: a player's click on the ground with the item in hand left air at the place; /setblock works for the alembic.
2. arcane_bellows, cinderpearl, shimmerleaf, magic_mirror, silverwood_sapling: set on stone by /setblock and gone some ticks later. Right for plants off their soil and a mirror
   without a wall; is it right for the bellows?
3. arcane_alembic does not break: a netherite pickaxe worked 600 ticks on it (arcane_door, arcane_pressure_plate and warded_glass likewise, which are owned: right only if
   the breaker is not the owner, and these had none).
4. /place feature thaumrust_3:ore_cinnabar, ore_infused_stone and two more changed nothing in a patch of stone 12 deep under grass at y 88 to 100: find out whether they refuse the
   place (chance, height, biome) or do nothing.
Done: each point is fixed or explained; `cargo test --locked` passes in both crates.

## Comments

### 2026-12-28T17:48:30Z · @hook-engineer

[hook-engineer] done: All four points explained from the Java and the recorded runs: no fault in the mod, no code changed. The failures come from the generic block and feature probes of the harness (4 follow_ups). Not replayed in the game: that the alembic breaks with nothing in front of it is inferred.
STATUS: done
HOOKS: none added or changed.
GAPS: no horizon gap.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked: domain crate 1004 passed, hooks crate 444 passed. The hooks crate first failed to compile (E0502, golems/water.rs:163) while another agent was writing that file; I did not touch it, and it passed about 4 minutes later. check-mods and the gate ran during that time and were not run again.

1. Alembic and bellows clicked on the ground: right. BlockCrucibleItem#a:73-90 places the alembic only where one of the four horizontal neighbours is a crucible, else returns false. BlockWoodenDeviceItem#onItemUseFirst:25-31 with #canPlaceBlockOnSide:97-120 refuses up and down and any side that is not a furnace, a crucible or two blocks from an infernal furnace. The contracts agree (arcane_alembic: 'placed by hand it goes beside a crucible and turns to it, never on another block'; arcane_bellows: second note). What expects otherwise is no contract line but the harness's generic stage 2_player_verify, which clicks the top of a stone.

2. Gone after /setblock on stone: right for all five. Bellows: BlockWoodenDevice#a:213-224 drops them on a neighbour's update when what they look at cannot hold them; they stay until that update, as in the original. Cinderpearl, shimmerleaf, silverwood sapling: BlockCustomPlant#canThisPlantGrowOnThisBlockID:52-54 allows grass, dirt and farmland (sand for the cinderpearl). Mirror: BlockMirror#a:117-150. No contract line expects them to stay on stone. Stage 7_break_block then reports 'there is no block'.

3. Alembic not broken: the run did not mine it, it hit a mob. Stage 3 of the same block uses thaumrust_3:tallow_golem_worker on the alembic (step 1003), which rightly puts a golem at 10.5 100 -0.5, between the player (z -1.5) and the block (z 0); step 1022 records the crosshair on that golem (kind entity). It is not removed. In the break the pickaxe's damage goes from 5 to 7 with no block broken: 2 is the wear of hitting a mob, a broken block costs 1. Same in firstrun4. The break command aims with a pick that sees only blocks (step_break in horizon-client agent/mod.rs), so it does not notice. The alembic has the same properties as the crucible (hardness 3, needs a tool, BlockCrucible:19-22), which broke in 21 ticks. The same golem explains '4_gui_none ... opened a container screen': that was the golem's screen. INFERRED, not seen: that the alembic breaks when nothing is in front of it.
   Arcane door, pressure plate, warded glass (and warded stones in firstrun4): right, for any player in survival, owner or not. With wardedStone on (the default) their hardness is -1 (BlockArcaneDoor:20, BlockWarded:20, BlockWoodenDevice#m:127-133), and removeBlockByPlayer lets only a creative player remove them. The pickaxe took no damage on them, so nothing was in the way there.

4. Ores: they place, and neither refuse nor do nothing. The recorded blocks after /place: 2 air_infused_stone, 1 cinnabar_ore, 1 amber_bearing_stone (firstrun4: 1 and 3 earth_infused_stone, 1 cinnabar_ore, 1 amber_bearing_stone), with as many stones fewer. The two more in the ticket are ore_amber and the second ore_infused_stone. The probe compares the total number of blocks that are not air (3468 = 3468), which an ore replacing stone cannot change. /place feature skips the placed feature's count, height and biome. The placed features' numbers match ThaumcraftWorldGenerator#generateSurface:178-214 for cinnabar (15 tries, y 0 to 50) and infused stone (8 veins, y 0 to 59).

## Resolution

### 2026-12-28T17:48:31Z · @conductor

All four points explained from the Java and the recorded runs: no fault in the mod, no code changed. The failures come from the generic block and feature probes of the harness (4 follow_ups). Not repl
