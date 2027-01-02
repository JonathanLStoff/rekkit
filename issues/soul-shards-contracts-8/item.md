---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-2-2
labels:
- key:entities-tests-b
- mod:oxidized_shards
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Contracts (B): the five spawned mobs and the cage mark

Write planning/mods/oxidized_shards.contract_b/<name>.json for the six, from the Java: every attribute of the outline gets a scenario at its level. Entities are 'oxidized_shards:<name>'. Random results need many mobs: summon about 30, kill them with /kill (no player involved), count the drops (the blaze: at least one rod, at most one each); for adults summon about 100 and expect no IsBaby:1b (a wrong port has 1 in 20). Looting: the player kills them with a Looting III sword. Burning: a mob without a helmet, at noon under open sky. cage_mark: give a soul_shard, spawn mobs from a filled cage, kill them as a player and expect the shard's souls unchanged, then kill a wild mob of the same kind and expect more; again after reload_chunk; slime: kill the big one, then a small one. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: all six files are valid JSON and every attribute is in a scenario's covers.

Size: ~110k tokens.
Covers: spawned_blaze, spawned_skeleton, spawned_wither_skeleton, spawned_zombie, spawned_zombie_villager, cage_mark
Read first: spec Spawned mobs in the original, Spawned mobs on Horizon, Cage mark, 2.1 Soul collection, 2.5 Filling a soul cage
Java: EntitySpawnedBlaze#a, EntitySpawnedSkeleton#bG, EntitySpawnedZombie#bG
Files: planning/mods/oxidized_shards.contract_b/spawned_blaze.json, planning/mods/oxidized_shards.contract_b/spawned_skeleton.json, planning/mods/oxidized_shards.contract_b/spawned_wither_skeleton.json, planning/mods/oxidized_shards.contract_b/spawned_zombie.json, planning/mods/oxidized_shards.contract_b/spawned_zombie_villager.json, planning/mods/oxidized_shards.contract_b/cage_mark.json

## Comments

### 2026-12-28T16:17:49Z · @test-smith

[test-smith] done: Six contract_b files written (five spawned mobs, cage_mark): 15 scenarios, every outlined attribute covered. None has been played: the mod does not exist yet.
Files: planning/mods/oxidized_shards.contract_b/spawned_blaze.json, planning/mods/oxidized_shards.contract_b/spawned_skeleton.json, planning/mods/oxidized_shards.contract_b/spawned_wither_skeleton.json, planning/mods/oxidized_shards.contract_b/spawned_zombie.json, planning/mods/oxidized_shards.contract_b/spawned_zombie_villager.json, planning/mods/oxidized_shards.contract_b/cage_mark.json
STATUS: done
TESTS: 15 scenarios added, 0 played. cargo test could not run: mods/oxidized_shards/Cargo.toml does not exist yet.
E2E: make e2e-mod DRY_RUN=1 could not run ('no mod oxidized_shards under mods/'). Instead all 15 were passed through e2e_harness.scenario_steps, which accepted every step; that proves the format, not the outcome. make e2e-gen ran: 'nothing new'; I did not review the draft entries in mods/oxidized_shards/tests/e2e_actions.json (not this ticket's files).
UNTESTED: the zombie's and zombie villager's rare drops (iron ingot, carrot, potato; player kills only); random armour; the Halloween pumpkin; whether the reload scenario's pigs all stood in the reloaded chunk (they spawn within 4 blocks of the cage and may cross a chunk border).
CHOICES: (1) 64 mobs per drop count instead of about 30, so that 'always one rod' and '0 to 2 rods' fall outside 15..49. The limits are statistical: a right port fails very rarely, and 0 to 2 rods would slip through about 1 time in 100. (2) /summon with NBT skips the mob's first setup, so the bow, sword and adult scenarios summon without NBT. (3) In cage_mark and the wither skull scenario the player's kills are '/damage ... minecraft:player_attack by @p'; in the pig and zombie scenarios wild mobs killed by the same command must give exactly 3 souls, so the check cannot pass because the command is not credited. The blaze Looting scenario uses real attacks. (4) cage_mark reads souls as 1024 - damage, uses full shards (tier 5 cage) and removes the cage after its first waves.
The other writer's folder was not opened or seen.

## Resolution

### 2026-12-28T16:17:49Z · @conductor

Six contract_b files written (five spawned mobs, cage_mark): 15 scenarios, every outlined attribute covered. None has been played: the mod does not exist yet.
