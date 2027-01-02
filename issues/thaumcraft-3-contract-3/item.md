---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:ent-test-projectiles-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Contract A: Alumentum, Frost Shard, Golem Dart, Magic Item, Following Item

Write one contract file per id from the Java: its attributes_values (health, armour, damage) where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Take every number from the spec sections and Java, never from the port.  An entity that shares its id with an item has _entity in its file name, so it does not overwrite the item's contract. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~170k tokens.
Covers: alumentum, frost_shard, golem_dart, magic_item, following_item
Read first: spec Alumentum projectile, Frost shard projectile, Golem dart entity, Magic and following items
Java: EntityFrostShard#j_, EntityFollowingItem#j_, EntitySpecialItem#c_
Files: planning/mods/thaumrust_3.contract/alumentum_entity.json, planning/mods/thaumrust_3.contract/frost_shard.json, planning/mods/thaumrust_3.contract/golem_dart.json, planning/mods/thaumrust_3.contract/magic_item.json, planning/mods/thaumrust_3.contract/following_item.json

## Comments

### 2026-12-28T00:01:54Z · @test-smith

[test-smith] done: Contract A for the alumentum, frost shard, golem dart, magic item and following item entities: 15 scenarios, every outlined attribute covered. None has been played: the entities are not in the port yet.
Files: planning/mods/thaumrust_3.contract/alumentum_entity.json, planning/mods/thaumrust_3.contract/frost_shard.json, planning/mods/thaumrust_3.contract/golem_dart.json, planning/mods/thaumrust_3.contract/magic_item.json, planning/mods/thaumrust_3.contract/following_item.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 15 scenarios added (alumentum 3, frost_shard 3, golem_dart 2, magic_item 4, following_item 3), not played. cargo test passes (1 test, none added).
E2E: dry-run pass. e2e-gen added one draft, the Axe of the Stream on an oak log; checked against ItemElementalAxe#a and its mark removed. The other drafts belong to other tickets and are left as they were.
UNTESTED: frost shard's double damage on an Enderman (a modern one teleports away from projectiles) and on a Firebat (same Java branch as the blaze that is tested); particles; magic item's 5 hit points and its fizz in lava; the dart as shot by an Iron Golem Guardian, left to iron_golem_guardian's contract.
NO attributes_values: none of the five is a living entity.
PORT MUST KEEP these NBT names, which the scenarios summon and read with: magic_item and following_item Item, Health, Age, Lifespan, gravity (following_item also type); frost_shard and golem_dart damage.
FROM THE JAVA: EntitySpecialItem#j_:58-60 applies gravity only while the item rises, so a magic item at rest hangs in the air. EntityFollowingItem without a target does fall. A following item's target is not saved.
ASSUMED: qa is the blaze, as the spec reads it. The lifespan scenario covers no outlined attribute (covers is empty).
COMMAND NEEDED: none.
The other contract folder was not opened.

## Resolution

### 2026-12-28T00:01:54Z · @conductor

Contract A for the alumentum, frost shard, golem dart, magic item and following item entities: 15 scenarios, every outlined attribute covered. None has been played: the entities are not in the port ye
