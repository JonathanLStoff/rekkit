---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-placers-a-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Golem placers: wood, clay, stone: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~170k tokens.
Covers: wood_golem_worker, clay_golem_worker, advanced_clay_golem_worker, stone_golem_worker, advanced_stone_golem_worker
Read first: spec Golem placers
Java: ItemGolemPlacer:114-207
Files: planning/mods/thaumrust_3.contract/wood_golem_worker.json, planning/mods/thaumrust_3.contract/clay_golem_worker.json, planning/mods/thaumrust_3.contract/advanced_clay_golem_worker.json, planning/mods/thaumrust_3.contract/stone_golem_worker.json, planning/mods/thaumrust_3.contract/advanced_stone_golem_worker.json

## Comments

### 2026-12-28T00:52:08Z · @test-smith

[test-smith] done: Contract A for the wood, clay, stone, advanced clay and advanced stone golem workers: 5 files, 20 scenarios, every outlined attribute covered. Not played yet: the port has none of these items.
Files: planning/mods/thaumrust_3.contract/wood_golem_worker.json, planning/mods/thaumrust_3.contract/clay_golem_worker.json, planning/mods/thaumrust_3.contract/stone_golem_worker.json, planning/mods/thaumrust_3.contract/advanced_clay_golem_worker.json, planning/mods/thaumrust_3.contract/advanced_stone_golem_worker.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 20 scenarios added (4 per item), none played live: contract-check reports these items as in the contract, not in the port. cargo test passes (its 1 existing test; no Rust test added).
E2E: dry-run pass. e2e-gen added 5 trigger_items; the use entries of these items have no draft mark. The file's 16 remaining draft marks belong to other things and were not checked.
UNTESTED: tooltips (core word, accessory names) and the core overlay sprite: no scenario step reads them. That the owner is this very player: the scenario only checks that Owner is set (a name or a UUID), because the Java saves a name and sword_of_the_zephyr.json in this folder uses a UUID for wolves. The random facing.
Cores are tested through a round trip (golem with GolemType, taken back by the Wand of the Apprentice, placed again), so no component name is assumed; those scenarios need the wand and the golem entities to work.
The scenarios read the saved keys HomeX/HomeY/HomeZ, HomeFacing, GolemType, Owner (EntityGolemBase#b:216-236), as the golem entity contracts here do.
COMMAND NEEDED: none.
I did not open or see the other contract folder.

## Resolution

### 2026-12-28T00:52:08Z · @conductor

Contract A for the wood, clay, stone, advanced clay and advanced stone golem workers: 5 files, 20 scenarios, every outlined attribute covered. Not played yet: the port has none of these items.
