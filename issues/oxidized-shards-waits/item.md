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

# oxidized_shards: refused items and long waits in the scenarios

More scenario mistakes from the first run in the game (traces read; the mod is right). Contract files: planning/mods/oxidized_shards.contract/*.json. Correct every scenario with the same mistake.

1. An item with damage equal to its maximum does not exist today: "Malformed item: Item stack damage 1024 was equal to or greater than maximum: 1024". Scenarios that give, hold or replace with oxidized_shards:soul_shard[damage=1024] (shard_types.json, shard_tiers.json, cage_filling.json, spawner_absorption.json) start from damage 1023 (1 soul) untyped instead, or from a blank shard where the original started from one, and expect one soul more (1022 after one kill).
2. Item functions want "type" where the scenario writes "function": {type:"minecraft:enchant_with_levels",...}: "No key type in MapLike[{function:...". Seen in "the enchanting table's enchantments give Soul Stealer to Vile Swords, never to iron swords". An item predicate or loot condition the same way.
3. The harness step that hits a mob answers {"health": 4.0, "health_before": 10.0, "hit": true}, without "value". "vile_sword: 6 attack damage in the hand, and a cow loses 6 (2)" must read the health and compare (10 before, 4 after).
4. "arrow damage caused by the player counts as the player's kill [b]": "Target is invulnerable to the given damage type". Read the step: a mob just summoned or just hurt, a damage type that needs a direct entity, or a mob that is immune to it; use the valid form (damage <target> 1000 minecraft:arrow by <projectile> from <player>, or a mob arrows can hurt).
5. Waiting. These take minutes of real time and hold the one game slot of the machine: "a diamond 10000 of 12800 ticks done is finished after a reload on the essence left" 708 s, "24 iron ore stop at 63 fragments ..." 270 s, "four wild cave spiders in reach stop ..." 325 s, "the crowd stops at 4, 8, 12 cave spiders ..." 313 s, "a cage makes none while 200 cage-made mobs ..." 195 s. Where a scenario only waits for ticks to pass, use the game's "tick sprint <n>" (as fast as the server can) followed by a wait for its end, or a higher tick rate, instead of real time; a check must keep its exact tick. If tick sprint cannot be used from a scenario, say why.

Do not run make e2e-gen, and do not start the game. A live suite is reading these files: write each file once, whole and valid. Done when: make contract-check MOD=oxidized_shards VERBOSE=1 has no notes, py -3 scripts/qa/lint_scenarios.py oxidized_shards prints 0. The run in the game is the conductor's; that does not make this ticket partial.

Measured, for 5: {"wait": 1000} takes 50 s of real time whatever the game's tick rate is (it counts 20 a second), so after "tick rate 200" and "tick step 10001" a wait of 1100 is enough, not 10000. For 4: the victim is an enderman, which no arrow hurts; use another mob.

## Comments

### 2026-12-28T22:44:42Z · @test-smith

[test-smith] done: Refused shards, the sword's hit and the arrow kill corrected, and long tick waits played at 100 or 200 ticks a second; contract-check has no notes, lint prints 0. Not played in the game.
Files: planning/mods/oxidized_shards.contract/cage_filling.json, planning/mods/oxidized_shards.contract/cage_mark.json, planning/mods/oxidized_shards.contract/cage_spawning.json, planning/mods/oxidized_shards.contract/shard_tiers.json, planning/mods/oxidized_shards.contract/shard_types.json, planning/mods/oxidized_shards.contract/soul_cage.json, planning/mods/oxidized_shards.contract/soul_collection.json, planning/mods/oxidized_shards.contract/soul_forge.json, planning/mods/oxidized_shards.contract/soul_forge_smelting.json, planning/mods/oxidized_shards.contract/spawned_skeleton.json, planning/mods/oxidized_shards.contract/spawned_zombie.json, planning/mods/oxidized_shards.contract/spawner_absorption.json, planning/mods/oxidized_shards.contract/vile_sword.json
STATUS: done
TESTS: 0 added; contract-check no notes, lint 0, cargo test 66 passed. No corrected scenario was played in the game.
E2E: dry-run pass. It rebuilt target/mods/oxidized_shards/horizon-mod/oxidized_shards.hmod while a live suite may have been running. make e2e-gen was not run: the ticket forbids it, though the brief's generic list asks for it.

1. Damage 1024: shard_types (4 scenarios) starts from an untyped shard of damage 1023 and expects 1022 after a kill. cage_filling is refused at 1023. spawner_absorption goes 1023 -> 823. shard_tiers: the untyped 0-soul picture and its comparison are removed, the pig 0-soul picture is now 1 soul ('Pig, Tier: 0, Killed: 1'), and in the [b] mob-name scenario the 0-soul part is removed together with the 1-soul photo that only served it.
RENAMED (an --only with the old name will not match): cage_filling 'a cage refuses 1 and 63 souls ...'; shard_types 'an untyped shard of 1 soul is typed by one kill of ...' (3) and '... leave a shard untyped, then a pig types it'; shard_tiers 'the mob's name comes first ...' without '; no Killed line at 0 souls'.
2. Item functions and predicates: no change needed. The files already had type: in both enchanting scenarios and in the light predicates; no 'function' or 'condition' key is left in any scenario.
3. vile_sword, both scenarios with this mistake: the cow's Health is read with a data step before and after the hit; before == 10 and before - after == 6.
4. The arrow victim is a cow (with a cow shard) instead of an enderman.
5. Waiting: each tick step of 36 or more in a frozen game keeps its exact count, and is played at tick rate 200 (forge files) or 100 (cage files), with a wait of the nominal time + 10% + 12. The rate before it is put back. Waits now add up to, against the measured or computed time before: diamond 10000/12800 72 s (708), 24 iron ore 31 s (270), four wild cave spiders 60 s (325), crowd 4/8/12 76 s (313), 200 cage-made mobs 46 s (195). These are sums of the wait steps, without the time commands take. Longest left: the four 12800-tick diamond scenarios of soul_forge_smelting, 73 to 83 s (were about 680 to 730). All scenarios' waits together: 2666 s. Also at rate 100 while the game runs: the two 1000-tick 'burns at noon ... [b]' waits and the empty cage's 450 ticks.
tick sprint was not used: tick step at a high rate was already measured to work here, and I had no run to show that sprint keeps an exact count from a frozen game.
RISK: if the server cannot keep near 100 or 200 ticks a second, a check comes before its steps are played and fails (or an 'is none' check passes early). Only the forge's 10001 steps at 200 were measured; the cage files at 100 were not. If one fails that way, lengthen its wait, not the step.
Left in real time: furnace recipes (up to 24 s), reloaded cages (up to 40 s), and Looting III blazes (57 s, many short waits between hits).

UNTESTED: the tooltip and the cage's refusal of a shard with 0 souls: the game refuses an item of damage 1024, so no such shard can exist.

## Resolution

### 2026-12-28T22:44:42Z · @conductor

Refused shards, the sword's hit and the arrow kill corrected, and long tick waits played at 100 or 200 ticks a second; contract-check has no notes, lint prints 0. Not played in the game.
