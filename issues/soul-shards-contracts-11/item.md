---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-2-2
labels:
- key:items-tests-souls-a
- mod:oxidized_shards
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Contracts (A): shard_types, spawner_absorption, cage_filling, soul_collection

Write planning/mods/oxidized_shards.contract/<name>.json for the 4, from the Java: every attribute of the outline gets a scenario at its level. Mobs: summon with NoAI, kill as the player, read the shard's damage and custom_data. Cover all 23 kinds of gives_souls (21 of the original and the two special forms) and some that give nothing. Slots: a shard in slot 9 fills, one in slot 10 does not. Spawner: setblock with SpawnData, survival mode (in creative the shard gains nothing). Cage: survival mode; damage 960 is tier 1; the Nether and the End by /execute in or a tp; the cage's data shows what filled it. A blaze shard of tier 3 is refused in the Overworld, one of tier 4 is not. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: the files are valid JSON and every attribute is in a scenario's covers.

Size: ~130k tokens.
Covers: shard_types, spawner_absorption, cage_filling, soul_collection
Read first: spec Souls by mob, Soul collection in detail, Shard on a spawner, Shard on a cage, 2.2 Shard types and home dimension
Java: CommonProxy#processShard, ItemShard#a, ItemShard#canSpawnhere
Files: planning/mods/oxidized_shards.contract/shard_types.json, planning/mods/oxidized_shards.contract/spawner_absorption.json, planning/mods/oxidized_shards.contract/cage_filling.json, planning/mods/oxidized_shards.contract/soul_collection.json

## Comments

### 2026-12-28T15:47:23Z · @test-smith

[test-smith] done: Contracts (A) written for shard_types, spawner_absorption, cage_filling and soul_collection: 24 scenarios, all 15 attributes covered at level 4. Never played: the mod has no crate yet.
Files: planning/mods/oxidized_shards.contract/shard_types.json, planning/mods/oxidized_shards.contract/spawner_absorption.json, planning/mods/oxidized_shards.contract/cage_filling.json, planning/mods/oxidized_shards.contract/soul_collection.json
STATUS: done. TESTS: 24 scenarios added (6 + 4 + 6 + 8), none played in a game. Checked by a script of mine: valid JSON, every attribute covered at its level, no unknown covers, brackets balanced, saved names defined, 23 kinds summoned. E2E: dry-run FAIL ('no mod oxidized_shards under mods/'); cargo test FAIL (no mods/oxidized_shards/Cargo.toml). Both can only pass once the crate exists. make contract-check: 36 problems before and after, all about the port or blocks/items of other tickets; it lists nothing about features, so it does not confirm these files. make test-gaps: 'facts missing on 2 of 2', not looked into. make e2e-gen created mods/oxidized_shards/tests/e2e_actions.json; I deleted it and its two empty folders, because no crate exists: run it again later. UNTESTED: the sound and particles of an absorbed spawner; no swing on the click; Soul Stealer's extra souls (not this ticket); cage-made mobs giving nothing (2.6, not this ticket). HOW: except for one kill by hand and one by a real bow, kills use '/damage ... minecraft:player_attack by @s', so the causing entity is the player (source.g() in CommonProxy#livingDeath). FROM THE SPEC, NOT THE JAVA SHOWN: in creative the spawner goes and the shard gains nothing; a wither skeleton shard also absorbs a wither_skeleton spawner. UNPROVEN HARNESS USE, check first if one fails while the port is right: 'use' on a block while the player is in the Nether or the End (reached by '/execute in ... run tp' at the patch's own coordinates, a 7x6x9 obsidian box filled there); 'use' in survival under tick freeze; the bow shot (use_item 1.5 at pitch 8). The box is left in the Nether and the End. I read parts of soul_cage.json and the start of cage_spawning.json in the same contract folder for their step conventions; I did not open the other writer's folder.

## Resolution

### 2026-12-28T15:47:24Z · @conductor

Contracts (A) written for shard_types, spawner_absorption, cage_filling and soul_collection: 24 scenarios, all 15 attributes covered at level 4. Never played: the mod has no crate yet.
