---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-2-2
labels:
- key:entities-tests-a
- mod:oxidized_shards
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Contracts (A): the five spawned mobs and the cage mark

Write planning/mods/oxidized_shards.contract/<name>.json for the six, from the Java: every attribute of the outline gets a scenario at its level. Entities are 'oxidized_shards:<name>'. Random results need many mobs: summon about 30, kill them with /kill (no player involved), count the drops (the blaze: at least one rod, at most one each); for adults summon about 100 and expect no IsBaby:1b (a wrong port has 1 in 20). Looting: the player kills them with a Looting III sword. Burning: a mob without a helmet, at noon under open sky. cage_mark: give a soul_shard, spawn mobs from a filled cage, kill them as a player and expect the shard's souls unchanged, then kill a wild mob of the same kind and expect more; again after reload_chunk; slime: kill the big one, then a small one. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: all six files are valid JSON and every attribute is in a scenario's covers.

Size: ~110k tokens.
Covers: spawned_blaze, spawned_skeleton, spawned_wither_skeleton, spawned_zombie, spawned_zombie_villager, cage_mark
Read first: spec Spawned mobs in the original, Spawned mobs on Horizon, Cage mark, 2.1 Soul collection, 2.5 Filling a soul cage
Java: EntitySpawnedBlaze#a, EntitySpawnedSkeleton#bG, EntitySpawnedZombie#bG
Files: planning/mods/oxidized_shards.contract/spawned_blaze.json, planning/mods/oxidized_shards.contract/spawned_skeleton.json, planning/mods/oxidized_shards.contract/spawned_wither_skeleton.json, planning/mods/oxidized_shards.contract/spawned_zombie.json, planning/mods/oxidized_shards.contract/spawned_zombie_villager.json, planning/mods/oxidized_shards.contract/cage_mark.json

## Comments

### 2026-12-28T16:16:56Z · @test-smith

[test-smith] done: Six contract files (five spawned mobs, cage_mark) with 21 scenarios; every outlined attribute is covered. None has been played: the mod does not exist yet, so the cargo test and the e2e dry run could not run.
Files: planning/mods/oxidized_shards.contract/spawned_blaze.json, planning/mods/oxidized_shards.contract/spawned_skeleton.json, planning/mods/oxidized_shards.contract/spawned_wither_skeleton.json, planning/mods/oxidized_shards.contract/spawned_zombie.json, planning/mods/oxidized_shards.contract/spawned_zombie_villager.json, planning/mods/oxidized_shards.contract/cage_mark.json, mods/oxidized_shards/tests/e2e_actions.json
STATUS: done
TESTS: 21 scenarios added, 0 played. Checked: valid JSON, and every attribute of the six in a scenario's covers (compared with features.json by script). `cargo test` failed: mods/oxidized_shards/Cargo.toml does not exist.
E2E: dry run not possible: "no mod 'oxidized_shards' under mods/". `make e2e-gen` ran and added 1 draft entry (a slime shard on a cage) to the e2e_actions.json already there; its draft entries are not reviewed. `make test-gaps` reports nothing missing.
HOW THE SCENARIOS WORK: drops are counted in a frozen world with 32 mobs 2 blocks apart, so stacks do not merge. Spawn set-up (bow, sword, adult) is tested with /summon without NBT, on the understanding that NBT makes /summon skip it. Each baby check first proves it can see a vanilla baby zombie; each burning check has a vanilla mob beside it, so no sun in the patch shows as such. cage_mark kills by hand, then kills a wild mob of the kind to prove the shard was able to gain.
MORE THAN THE TICKET ASKED: 256 wither skeletons, zombies and zombie villagers are killed with `/damage ... by @p` and Looting III to find the rare player-only drops (skull; iron, carrot or potato). Those rare zombie drops follow the spec's choice of the template's table, not a list in the mod's Java.
CHANCE: a right port fails the rare-drop scenarios about once in 2 million runs if the chance is 5.5% a mob; a port with vanilla's 5% babies passes the 128-mob adult check about once in 700.
UNTESTED: whether reload_chunk really unloads the pig in the cage_mark reload scenario: it checks the pig is there afterwards, not that it was read from disk. Not outlined, so no scenario: the Halloween pumpkin, a blaze's experience needing a player, item pick-up by difficulty.
The other contract folder (contract_b) was not seen.

### 2026-12-28T16:16:57Z · @conductor

Report filed, status not changed to done: For more information, try '--help'.. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T16:37:10Z · @conductor

Six contract files (five spawned mobs, cage_mark) with 21 scenarios; every outlined attribute is covered. None has been played: the mod does not exist yet, so the cargo test and the e2e dry run could
