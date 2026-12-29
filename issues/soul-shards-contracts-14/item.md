---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-2-2
labels:
- key:items-tests-souls-b
- mod:oxidized_shards
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Contracts (B): shard_types, spawner_absorption, cage_filling, soul_collection

Write planning/mods/oxidized_shards.contract_b/<name>.json for the 4, from the Java: every attribute of the outline gets a scenario at its level. Mobs: summon with NoAI, kill as the player, read the shard's damage and custom_data. Cover all 23 kinds of gives_souls (21 of the original and the two special forms) and some that give nothing. Slots: a shard in slot 9 fills, one in slot 10 does not. Spawner: setblock with SpawnData, survival mode (in creative the shard gains nothing). Cage: survival mode; damage 960 is tier 1; the Nether and the End by /execute in or a tp; the cage's data shows what filled it. A blaze shard of tier 3 is refused in the Overworld, one of tier 4 is not. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: the files are valid JSON and every attribute is in a scenario's covers.

Size: ~130k tokens.
Covers: shard_types, spawner_absorption, cage_filling, soul_collection
Read first: spec Souls by mob, Soul collection in detail, Shard on a spawner, Shard on a cage, 2.2 Shard types and home dimension
Java: CommonProxy#processShard, ItemShard#a, ItemShard#canSpawnhere
Files: planning/mods/oxidized_shards.contract_b/shard_types.json, planning/mods/oxidized_shards.contract_b/spawner_absorption.json, planning/mods/oxidized_shards.contract_b/cage_filling.json, planning/mods/oxidized_shards.contract_b/soul_collection.json

## Comments

### 2026-12-28T15:54:36Z · @test-smith

[test-smith] done: 4 contract_b files, 28 scenarios; every outlined attribute is in a covers. Valid JSON, but never played: the mod has no code yet.
Files: planning/mods/oxidized_shards.contract_b/shard_types.json, planning/mods/oxidized_shards.contract_b/spawner_absorption.json, planning/mods/oxidized_shards.contract_b/cage_filling.json, planning/mods/oxidized_shards.contract_b/soul_collection.json
STATUS: done
TESTS: 28 scenarios added (shard_types 6, soul_collection 9, spawner_absorption 6, cage_filling 7). None has been run in the game or seen to fail. A script checked JSON, regex syntax and that covers match the outline exactly.
E2E: dry-run FAIL, 'no mod oxidized_shards under mods/'; cargo test FAIL, mods/oxidized_shards/Cargo.toml does not exist. Both expected before the scaffold. make e2e-gen ran and added nothing; mods/oxidized_shards/tests/e2e_actions.json exists on disk after it.
INDEPENDENCE: I did not open the other writer's folder, but the brief printed the names of 24 scenarios already in the contract for these features, so I saw those names (not their steps) before writing.
ASSUMPTIONS to check on the first run: (1) most kills use /damage ... minecraft:player_attack by @s; only one uses a real punch and one a real bow (aim: yaw 0, pitch 15). (2) The cage's data keys are not in the spec: the checks look for the mob id and a key containing 'tier' followed by the number. If the port names the key otherwise, the filled-cage checks fail and the empty-cage check proves nothing. (3) The Nether and End scenarios build a hollow stone box at the patch's coordinates in that dimension, and assume the patch's y is valid there and that setblock/use/expect_data steps act in the player's dimension. If one fails midway the player stays in that dimension, so they are last in cage_filling.json. (4) hold followed by use with keep is assumed to click with the held stack.
FROM THE SPEC, NOT THE JAVA SHOWN: a creative player's shard gains nothing at a spawner; the custom_data format.
UNTESTED: a spawner of minecraft:wither_skeleton or zombie_villager with a flagged shard (port addition, no Java); reading the redstone signal on filling and the creative player keeping the shard at a cage (not in these attributes); Soul Stealer's extra souls (its own feature); Thaumcraft's two mobs (not ported).

## Resolution

### 2026-12-28T15:54:36Z · @conductor

4 contract_b files, 28 scenarios; every outlined attribute is in a covers. Valid JSON, but never played: the mod has no code yet.
