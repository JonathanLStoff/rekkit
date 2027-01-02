---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:ent-test-carriers-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Contract B: Wood Golem, Clay Golem, Advanced Clay Golem, Stone Golem, Advanced Stone Golem

Write one contract file per id from the Java: its attributes_values (health, armour, damage) where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Take every number from the spec sections and Java, never from the port. Place golems with their placer item, since a summoned one has no home.  Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~170k tokens.
Covers: wood_golem, clay_golem, advanced_clay_golem, stone_golem, advanced_stone_golem
Read first: spec Golem base entity, Wood golem entity, Clay golem entity, Advanced clay golem entity, Stone golem entity, Advanced stone golem entity
Java: EntityGolemBase#customInteraction, ItemGolemPlacer#spawnCreature
Files: planning/mods/thaumrust_3.contract_b/wood_golem.json, planning/mods/thaumrust_3.contract_b/clay_golem.json, planning/mods/thaumrust_3.contract_b/advanced_clay_golem.json, planning/mods/thaumrust_3.contract_b/stone_golem.json, planning/mods/thaumrust_3.contract_b/advanced_stone_golem.json

## Comments

### 2026-12-28T00:06:45Z · @test-smith

[test-smith] done: Contract B for the five golems: 30 scenarios, every outlined attribute covered; not yet run in game (no port code).
Files: planning/mods/thaumrust_3.contract_b/wood_golem.json, planning/mods/thaumrust_3.contract_b/clay_golem.json, planning/mods/thaumrust_3.contract_b/advanced_clay_golem.json, planning/mods/thaumrust_3.contract_b/stone_golem.json, planning/mods/thaumrust_3.contract_b/advanced_stone_golem.json
STATUS: done
TESTS: 30 scenarios added in 5 files; every outlined attribute is covered at its level (compared with features.json). None has been run in game: the port has no golems yet, so no scenario has been seen to pass or to fail. cargo test passes (1 test, none of it about golems).
E2E: dry-run pass, e2e-gen added nothing. The dry run does not show that these steps work in game.
UNTESTED: walking speed (0.28 / 0.36, Bowtie x1.1), sounds, creeper avoidance, doors, double chests, sided containers, perception and Spectacles range, the Fez's faster healing: none is an outlined attribute.
ASSUMED, to confirm on the first run: (1) the placer's core is custom_data={core:N}, N 0-4 as in the original's damage % 16; the spec says only 'components'. (2) interact_entity uses the item in the main hand, or opens the screen, and does not clear the inventory. (3) `node level` replies with the level as the number that "save" reads. (4) the golem's own slots are 300 and up in Container order, and "key": "escape" closes its screen. (5) /item replace, /damage ... by, /xp query and active_effects in entity data work in Horizon. (6) nine inserts of 64 fill a dispenser.
Carried items are measured by what is left in the chest or on the ground, so the tests do not depend on how the port stores its data. The carry limit after a reload uses the strength core (32) for wood, clay and stone; the advanced ones exist only with the basic core (16).
COMMAND NEEDED: none.
OTHER FOLDER: I never opened thaumrust_3.contract, but I ran `make contract-compare ARGS=--help` expecting a usage text and it printed the comparison, with short extracts of writer A's wand, worktable and block contracts. It showed that A has no golem files yet, so nothing about these five was seen.

## Resolution

### 2026-12-28T00:06:46Z · @conductor

Contract B for the five golems: 30 scenarios, every outlined attribute covered; not yet run in game (no port code).
