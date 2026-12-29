---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: soul-shards-4
labels:
- ticket
- step:4
- mod:oxidized_shards
- role:test-smith
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: scenarios the parity check found missing

Scenarios the parity check found missing or wrong. Expectations from the spec (corrected today) and the Java, never from the port.

1. soul_shard.json: "two do not combine in an anvil (2)" and "two worn ones give nothing in an anvil, where two iron swords combine (2) [b]" are wrong: two shards combine in an anvil (both souls and 122 more, at most 1024, the left one's mob, also when the right one holds another mob). Rewrite them, give them the attribute's new wording from the outline in `covers`, and keep the ones for the crafting grid and the grindstone.
2. cage_spawning.json: scenarios for a slime cage (spawns, and the mobs are not stuck in blocks), a zombified piglin cage (all grown, none on a chicken; a tier 4 or 5 cage and enough waves), an ocelot cage (needs grass or leaves and y 63 or higher; make the tier 5 one spawn without). The wait after a full crowd is one tick longer than the delay only if a scenario can measure it; the unit test covers it otherwise.
3. soul_cage.json: the mob inside a filled cage: a photo that differs between an empty and a filled cage, and a wither skeleton cage that looks like a skeleton cage, if photos can show it.
4. A mob killed by TNT a player lit gives no soul.

Files: planning/mods/oxidized_shards.contract/{soul_shard,cage_spawning,soul_cage,soul_collection}.json
Done when: make contract-check MOD=oxidized_shards VERBOSE=1 is clean and without notes, and py -3 scripts/qa/lint_scenarios.py oxidized_shards prints 0. Playing them is step 8, that does not make this ticket partial.

## Comments

### 2026-12-28T19:34:44Z · @test-smith

[test-smith] done: Two anvil scenarios rewritten and 7 added (slime, zombified piglin, two ocelot, late wave, cage look, player-lit TNT). contract-check clean, lint 0, dry run passes. None has been played yet.
Files: planning/mods/oxidized_shards.contract/soul_shard.json, planning/mods/oxidized_shards.contract/cage_spawning.json, planning/mods/oxidized_shards.contract/soul_cage.json, planning/mods/oxidized_shards.contract/soul_collection.json
STATUS: done
TESTS: 7 scenarios added, 2 rewritten, none played (step 8); cargo test 64 passed, 0 failed (no Rust test added)
E2E: dry-run pass (25166 steps)
UNTESTED: a tier 4 slime cage (its rule hangs on slime chunk, height and chance); the lost-wave tick for tiers 1 and 2 with no player near (only the full crowd is measured).
SOURCE: assets/decompiled/soulshards is not in this worktree (java-show: "No such folder"), so every expectation is from the spec alone, not checked against the Java.
Anvil: checks the sum (900 and 800 damage give 554), the cap, the left mob with another mob on the right, the special flag, an untyped left shard. The grid and grindstone scenarios keep their steps, with the new covers wording.
Slime: tier 5, 6 waves between pillars; probes just inside the box of each size (NBT Size 0, 1, 3) count any block there.
Piglin: tier 5, 30 waves, at least 90 mobs, no IsBaby, no chicken.
Ocelot: plots lie at y 100, so the below-63 case uses a room 50 blocks lower (floor y 50), filled with stone at the end.
Late wave: a scenario can measure it: crowd full at tick 1, nothing through tick 41, a wave at tick 42.
Cage look: photos are taken under tick freeze from before the filling, so no flame or spin should differ. It assumes the filled cage reaches the client while frozen; if photo cage_skeleton equals cage_empty, look at that first. The pixel limits (100 changed, 20 same) are estimates.
TNT: a real TNT block lit by flint and steel, then damage of type player_explosion by the player, then a player_attack kill that does count.
make e2e-gen appended 46 unchecked draft interactions and a custom_recipe_types entry to mods/oxidized_shards/tests/e2e_actions.json. Restored to HEAD: outside this ticket.

## Resolution

### 2026-12-28T19:34:45Z · @conductor

Two anvil scenarios rewritten and 7 added (slime, zombified piglin, two ocelot, late wave, cage look, player-lit TNT). contract-check clean, lint 0, dry run passes. None has been played yet.
