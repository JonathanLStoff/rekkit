---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-2-2
labels:
- key:block_entities-tests-cage-b
- mod:oxidized_shards
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Contracts (B): soul cage and its spawning

Write planning/mods/oxidized_shards.contract_b/soul_cage.json (shape, facing, faces, gui null, scenarios) and cage_spawning.json (scenarios). Every attribute of the two in the outline, those of the blocks part too, gets a scenario at its level. Fill the cage by using a typed soul_shard on it; souls (damage 1024 minus souls) give the tier. Expectations from the Java: waves of 2, 4, 4, 6, 6; 400, 200, 100, 100, 40 ticks; never more than twice a wave. A zombie cage makes oxidized_shards:spawned_zombie, not minecraft:zombie. Mobs land up to 4 blocks sideways of the cage's corner and 1 up or down, one try each: give them a flat, closed, empty room with a floor one below the cage, count over several waves, and never expect every mob of one wave. Dark room for tiers 1 to 4 with zombies, lit grass for cows, lit room for tier 5; tier 5 also with the room filled with stone or water: none. Signal: the cage reads it when a neighbour changes and when it is filled. Test both at tier 5: a redstone block put down beside a filled cage stops it, and a cage filled beside one makes no first wave. Drops: a filled cage broken gives a shard with its tier's first souls and never the special flag, an empty one only itself. Player distance: tp the player 30 blocks away in a loaded chunk. Done: both files valid, each outlined attribute covered.

Size: ~130k tokens.
Covers: soul_cage, cage_spawning
Read first: spec 2.6 Soul cage spawning, Soul cage block entity, Soul cage spawn rules, Spawned mobs on Horizon, Soul cage drops, Soul cage signal
Java: BlockCage:8-61, TESoulCage:20-126
Files: planning/mods/oxidized_shards.contract_b/soul_cage.json, planning/mods/oxidized_shards.contract_b/cage_spawning.json

## Comments

### 2026-12-28T16:08:34Z · @test-smith

[test-smith] done: Contracts (B) for soul_cage (facts, 10 scenarios) and cage_spawning (15 scenarios) written from the Java; all 15 outlined attributes covered. Never played: the mod has no code yet.
Files: planning/mods/oxidized_shards.contract_b/soul_cage.json, planning/mods/oxidized_shards.contract_b/cage_spawning.json
STATUS: done
TESTS: 25 scenarios added, 0 played (no port exists).
E2E: not run. `cargo test` and `make e2e-mod DRY_RUN=1` both stop because mods/oxidized_shards has no crate yet; `make e2e-gen` added nothing. Instead, every scenario was put through the harness's own scenario_steps without an error, and the wave-size check was seen to fail on 5 mobs where 6 are expected.
UNTESTED: smoke, flame and the spinning mob (not outlined attributes); ghast, slime, bat, ocelot, silverfish and the other mobs' own spawn rules (the outline names zombie and cow only); a signal through a powered block.

How they work: a closed 13x13 room, its floor's top one below the cage, player on the roof. Time is frozen and moved with `tick step`; each step is followed by a `wait` 10 ticks longer. Wave sizes are the maximum over 5 to 13 waves, since each mob has one try. Waits are checked to within 2 ticks. Cave spiders are used for counts, because they collide less than zombies; zombie cages are checked separately for oxidized_shards:spawned_zombie.

Not proven until the first live run: that `wait` runs on while the game is frozen (harness.md says to do it so, no other contract has that exact pair), and that `execute store result ... if entity` answers 'Test passed' or 'Test failed' through horizon-ctl. If many scenarios fail together, look at these two first.
Chance: a tier 1 wave can come out empty, so most tier 1 checks look at two or more waves. The reload timing check looks at one wave; by my estimate it fails by chance about once in 400 runs.
Length: about 27 minutes of waits at 20 ticks a second, the longest scenario about 4.5 minutes.
The other writer's folder was not opened. The generator was a scratchpad script and is not in the repository.

## Resolution

### 2026-12-28T16:08:34Z · @conductor

Contracts (B) for soul_cage (facts, 10 scenarios) and cage_spawning (15 scenarios) written from the Java; all 15 outlined attributes covered. Never played: the mod has no code yet.
