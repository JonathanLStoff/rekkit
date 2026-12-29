---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: soul-shards-8
labels:
- ticket
- step:8
- mod:oxidized_shards
- role:test-smith
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: scenario mistakes the replay in the game showed

What the replay in the game showed (planning/mods/oxidized_shards.contract/*.json). The forge and cage behave; these are scenario mistakes. Correct every scenario with the same mistake.

1. CORRECTION of oxidized-shards-scenarios point 1, which was wrong: "/setblock x y z minecraft:air" also skips the drops, as in vanilla (UPDATE_SKIP_BLOCK_ENTITY_SIDEEFFECTS). Only "setblock x y z minecraft:air destroy" (or mining, an explosion) runs the removal step; it also drops the block itself as an item (as if mined without a tool; count by item id). Affects: "a reloaded wither skeleton cage ...", "wither skeleton and zombie villager cages drop ordinary ...", "a filled soul cage gives back a shard with only its tier's first souls ...", "a filled cage gives its shard also to the hand, to setblock ...", "5 diamonds, 7 coal and 9 sticks come out exactly once ...", "soul forge: replaced by a command ..." (reword the names that promise /setblock).
2. /give flashes a fake item entity at the player for one tick. While the game is frozen it stays and is counted: "a filled cage takes a new shard and the first is lost" found 2 shards that nobody can pick up. Let the game run a few ticks after the gives (tick step 3), or use "item replace entity @s hotbar.0 with ..." instead of give.
3. {"command": "tick step N"} now waits until the N ticks have run, however slow the computer is (harness, 42ef311f). Remove the {"wait": ...} that only waited for them. A scenario that lets N ticks pass at "tick rate 100" or 200 WITHOUT freezing must use tick freeze + tick step N instead, because a busy computer does not reach the rate: "spawned_zombie burns ...", "spawned_skeleton burns ...", and any other. A tick step sent as {"ctl": ["command", "tick step N"]} does not wait: write it as {"command": ...}. Entities burn and items fall during steps.
4. The harness step that fills a container ({"container": ...} with an item) cannot fill a mod's own block: "container is full". Use "item replace block x y z container.N with ...", as the other forge scenarios do: "5 iron ore are all smelted ...", "24 iron ore stop at 63 ...", "8 iron ore on one essence ...", "whichever way it faces, a hopper below ...".
5. "a creative player's shard removes the spawner but keeps its 64 souls [b]" finds minecraft:water[level=3] where air is expected: natural water beside the plot flowed in. Expect "not a spawner" (execute unless block ... minecraft:spawner) instead of air, here and in the other spawner scenarios.

Failed for no reason of their own (the computer was at 100%): one with "the integrated server stopped or did not answer within 10 s". Leave "of 256 zombie villagers ..." alone; it is being looked at. The list of all failed names: tmp/qa/failed2.txt; read a failure's trace with py -3 scripts/qa/try.py --why "<name>" if you need it.

Do not run make e2e-gen, do not start the game. Files: planning/mods/oxidized_shards.contract/*.json. Done when: make contract-check MOD=oxidized_shards VERBOSE=1 has no notes, py -3 scripts/qa/lint_scenarios.py oxidized_shards prints 0. The run in the game is the conductor's; that does not make this ticket partial.

## Comments

### 2026-12-29T00:39:37Z · @test-smith

[test-smith] done: All five scenario mistakes corrected in every scenario that had them; contract-check has no notes, the lint prints 0. Not replayed in the game.
Files: planning/mods/oxidized_shards.contract/cage_filling.json, planning/mods/oxidized_shards.contract/cage_mark.json, planning/mods/oxidized_shards.contract/cage_spawning.json, planning/mods/oxidized_shards.contract/settings.json, planning/mods/oxidized_shards.contract/shard_tiers.json, planning/mods/oxidized_shards.contract/soul_cage.json, planning/mods/oxidized_shards.contract/soul_forge.json, planning/mods/oxidized_shards.contract/soul_forge_smelting.json, planning/mods/oxidized_shards.contract/spawned_skeleton.json, planning/mods/oxidized_shards.contract/spawned_zombie.json, planning/mods/oxidized_shards.contract/spawner_absorption.json
STATUS: done. TESTS: 0 added; cargo test 66 passed, 0 failed. E2E: dry-run pass (no game started, e2e-gen not run, as the ticket says). (1) 27 removals that expect drops now use 'setblock ... minecraft:air destroy', also in 'a typed shard of tiers 1 to 5 fills a cage and is used up' and 'shard_tiers: a cage takes a shard from 64 souls ...'. Where the block's own item was expected 0 after it, it is now 1 (one cage, one forge). Three scenarios have new names: 'a filled cage gives its shard also to the hand, to setblock destroy and to a creative player [b]'; 'soul forge: destroyed by a command, it drops its contents and itself [b]'; '5 diamonds, 7 coal and 9 sticks come out exactly once, broken by hand, by pickaxe or by setblock destroy'. (2) 'a filled cage takes a new shard ...' and 'a typed shard of tiers 1 to 5 ...' run 3 ticks after the shard is used and before item entities are counted, then move away the mobs those ticks spawn. The second one had passed for the wrong reason: the item /give flashes has the same damage as the shard it expected from the cage, so its count of 1 came from that item. (3) 572 waits after a tick step removed; 11 before a photo kept at 10 or less, so the client can draw. Frozen and stepped now: both noon scenarios of the zombie and of the skeleton (235 and 1200 ticks), 'an empty soul cage does nothing ...' (480 ticks), and the three rate-20 hopper scenarios of the forge; 'whichever way it faces ...' failed because the game had not run the 40 and 100 ticks, not because of a full container. '8 iron ore on one essence ...' also already used item replace and failed only on ticks. (4) the two 'insert' steps ('5 iron ore ...', '24 iron ore ...') are item replace. (5) 23 'expect air' checks in spawner_absorption and settings are 'execute unless block ... minecraft:spawner'. No change to: 'vile_sword: attack damage 1 bare ...' and 'a wither skeleton holds a stone sword in the Overworld [b]', whose logs show only 'the integrated server ... did not answer within 10 s', so more than the one scenario the ticket mentions failed for that reason; and 'of 256 zombie villagers ...', left alone as told. UNTESTED: whether the corrected scenarios pass in the game.

## Resolution

### 2026-12-29T00:39:38Z · @conductor

All five scenario mistakes corrected in every scenario that had them; contract-check has no notes, the lint prints 0. Not replayed in the game.
