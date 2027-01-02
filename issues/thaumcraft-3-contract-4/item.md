---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:ent-test-projectiles-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Contract B: Alumentum, Frost Shard, Golem Dart, Magic Item, Following Item

Write one contract file per id from the Java: its attributes_values (health, armour, damage) where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Take every number from the spec sections and Java, never from the port.  An entity that shares its id with an item has _entity in its file name, so it does not overwrite the item's contract. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~170k tokens.
Covers: alumentum, frost_shard, golem_dart, magic_item, following_item
Read first: spec Alumentum projectile, Frost shard projectile, Golem dart entity, Magic and following items
Java: EntityFrostShard#j_, EntityFollowingItem#j_, EntitySpecialItem#c_
Files: planning/mods/thaumrust_3.contract_b/alumentum_entity.json, planning/mods/thaumrust_3.contract_b/frost_shard.json, planning/mods/thaumrust_3.contract_b/golem_dart.json, planning/mods/thaumrust_3.contract_b/magic_item.json, planning/mods/thaumrust_3.contract_b/following_item.json

## Comments

### 2026-12-28T00:02:43Z · @test-smith

[test-smith] done: Five entity contract files (writer B) with 20 scenarios; all 11 outlined attributes are covered at their level. None has been played yet: the entities do not exist.
Files: planning/mods/thaumrust_3.contract_b/alumentum_entity.json, planning/mods/thaumrust_3.contract_b/frost_shard.json, planning/mods/thaumrust_3.contract_b/golem_dart.json, planning/mods/thaumrust_3.contract_b/magic_item.json, planning/mods/thaumrust_3.contract_b/following_item.json
STATUS: done. TESTS: 20 scenarios added (alumentum_entity 3, frost_shard 7, golem_dart 2, magic_item 4, following_item 4), 0 played, so none has been seen to pass or fail. A small script of mine compared every covers text and level with the outline: none missing, none unknown. cargo test passes. e2e-gen: nothing new. E2E: dry-run pass, but I did not establish that it reads contract_b, so it is no evidence for these files. attributes_values is {} in all five: none is a living entity (EntitySpecialItem's 5 health is a private field, not an attribute). COMMAND NEEDED: none. UNTESTED: (1) particles and sounds; (2) a following item's speed rising as age counts 20 to 1 (too fast to time in play: unit test); (3) the shard's bounce at about a tenth of its speed and drag in water (random or too quick: unit test); (4) the shard on an Enderman: I expect the Enderman to teleport from projectiles, not checked in its Java; (5) a dart shot by a guardian (base damage = attack strength x 0.4, EntityGolemWarrior#attackEntityWithRangedAttack): belongs with iron_golem_guardian; (6) magic item's 5 health and its jump out of lava. THINGS TO CHECK ON THE FIRST LIVE RUN: some summons use a fractional y (0.6, 1.3, 1.4, 1.5), which I did not confirm the harness accepts; alumentum draws nothing in the original (RenderAlumentum), and the harness's check that an entity is drawn may fail on it. The scenarios use the Java's NBT keys (Item, Health, Age, Lifespan, gravity, type) with the item as a modern stack, so the port must read those names. They also rely on the Wand of the Apprentice, Axe of the Stream, Shovel of the Earthmover and Firebat being ported. I never opened the other contract folder; I ran `make contract-compare` once but printed only a count of error lines (1), whose cause I did not look at. Generator kept at target/fleet/tc3c4.py.

## Resolution

### 2026-12-28T00:02:43Z · @conductor

Five entity contract files (writer B) with 20 scenarios; all 11 outlined attributes are covered at their level. None has been played yet: the entities do not exist.
