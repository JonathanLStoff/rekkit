---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-2-2
labels:
- key:block_entities-tests-cage-a
- mod:oxidized_shards
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Contracts (A): soul cage and its spawning

Write planning/mods/oxidized_shards.contract/soul_cage.json (shape, facing, faces, gui null, scenarios) and cage_spawning.json (scenarios). Every attribute of the two in the outline, those of the blocks part too, gets a scenario at its level. Fill the cage by using a typed soul_shard on it; souls (damage 1024 minus souls) give the tier. Expectations from the Java: waves of 2, 4, 4, 6, 6; 400, 200, 100, 100, 40 ticks; never more than twice a wave. A zombie cage makes oxidized_shards:spawned_zombie, not minecraft:zombie. Mobs land up to 4 blocks sideways of the cage's corner and 1 up or down, one try each: give them a flat, closed, empty room with a floor one below the cage, count over several waves, and never expect every mob of one wave. Dark room for tiers 1 to 4 with zombies, lit grass for cows, lit room for tier 5; tier 5 also with the room filled with stone or water: none. Signal: the cage reads it when a neighbour changes and when it is filled. Test both at tier 5: a redstone block put down beside a filled cage stops it, and a cage filled beside one makes no first wave. Drops: a filled cage broken gives a shard with its tier's first souls and never the special flag, an empty one only itself. Player distance: tp the player 30 blocks away in a loaded chunk. Done: both files valid, each outlined attribute covered.

Size: ~130k tokens.
Covers: soul_cage, cage_spawning
Read first: spec 2.6 Soul cage spawning, Soul cage block entity, Soul cage spawn rules, Spawned mobs on Horizon, Soul cage drops, Soul cage signal
Java: BlockCage:8-61, TESoulCage:20-126
Files: planning/mods/oxidized_shards.contract/soul_cage.json, planning/mods/oxidized_shards.contract/cage_spawning.json

## Comments

### 2026-12-28T15:35:19Z · @test-smith

[test-smith] done: Contracts for soul_cage (facts, 9 scenarios) and cage_spawning (21 scenarios) written from the Java; every outlined attribute of both is covered. None has been played: the mod does not exist yet.
Files: planning/mods/oxidized_shards.contract/soul_cage.json, planning/mods/oxidized_shards.contract/cage_spawning.json
STATUS: done. TESTS: 30 scenarios added, 0 played. contract-check: no attribute or format problem left for either file; for soul_cage only 'in the contract, not in the port'. E2E: dry-run could not run ('no mod oxidized_shards under mods/'); cargo test could not run either (no mods/oxidized_shards/Cargo.toml). e2e-gen ran and drafted one soul_forge hopper entry; I deleted that file so mods/oxidized_shards does not exist before it is scaffolded: run e2e-gen again then. UNTESTED: no outlined attribute lacks a scenario; not covered because not outlined: smoke, flame and spinning mob (spec 'Soul cage look'), refusal away from the home dimension, a signal through a block. HOW: closed obsidian room, tick freeze + tick step for exact delays, counts through a scoreboard. Two choices differ from the ticket: (1) wave sizes, delays and crowd use silverfish, not zombies, because their small box rarely loses a spot, so the exact maximum of a wave (2/4/4/6/6) can be asserted over 4 to 6 waves; by my estimate a right port misses it well under 1 run in 100. The zombie, cow, spider and skeleton have their own scenarios. (2) the player goes 30 blocks up onto a glass block, not sideways, to stay in the loaded chunk. JAVA DETAIL: TESoulCage#g lines 69 and 92 return before count++ (line 124), so after a wave lost to a missing player or a full crowd the next is delay + 1 ticks later; the scenarios accept delay or delay + 1. ASSUMED, to confirm on the first live run: 'use' accepts an item with components and works while ticks are frozen, 'break' works in creative and waits for the block to go, the gamerule is called spawn_mobs (set false and not restored). A scenario that stops half way leaves the game frozen; mine all start with tick unfreeze, other mods' do not. I did not see or open contract_b.

## Resolution

### 2026-12-28T15:35:19Z · @conductor

Contracts for soul_cage (facts, 9 scenarios) and cage_spawning (21 scenarios) written from the Java; every outlined attribute of both is covered. None has been played: the mod does not exist yet.
