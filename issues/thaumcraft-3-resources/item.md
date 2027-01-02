---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-resources-a-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Resources 1 of 2: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. alumentum and iron_golem_guardian are also entities, whose contracts are in <id>_entity.json: write only the item here. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~192k tokens.
Covers: alumentum, thaumium_ingot, quicksilver, magic_tallow, zombie_brain, amber
Read first: spec Resources and shards
Java: ItemResource:104-117, BehaviorDispenseAlumetum:6-28
Files: planning/mods/thaumrust_3.contract/alumentum.json, planning/mods/thaumrust_3.contract/thaumium_ingot.json, planning/mods/thaumrust_3.contract/quicksilver.json, planning/mods/thaumrust_3.contract/magic_tallow.json, planning/mods/thaumrust_3.contract/zombie_brain.json, planning/mods/thaumrust_3.contract/amber.json

## Comments

### 2026-12-28T02:16:49Z · @test-smith

[test-smith] done: Contract A for alumentum, thaumium_ingot, quicksilver, magic_tallow, zombie_brain and amber: 13 scenarios, every outlined attribute covered at its level. Dry run passes; nothing played live, as the port has none of these items yet.
Files: planning/mods/thaumrust_3.contract/alumentum.json, planning/mods/thaumrust_3.contract/thaumium_ingot.json, planning/mods/thaumrust_3.contract/quicksilver.json, planning/mods/thaumrust_3.contract/magic_tallow.json, planning/mods/thaumrust_3.contract/zombie_brain.json, planning/mods/thaumrust_3.contract/amber.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 13 scenarios added (alumentum 4, thaumium_ingot 2, quicksilver 2, magic_tallow 2, zombie_brain 1, amber 2); no Rust tests added; cargo test passes (1 test in the crate). contract-check: the six items give only 'in the contract, not in the port', expected before the build.
E2E: dry-run pass (no scenario has been played live). make e2e-gen added one trigger item, thaumrust_3:alumentum, which is right (right-click throws it, ItemResource#a:104-117). Other entries marked draft in that file were there before and were not checked.
UNTESTED: the throwing sound (random.bow, volume 0.3, pitch 0.4/(0.8..1.2)): unit test. The full 6400-tick burn is read from the furnace's lit_total_time, not waited out. The random experiment when TALLOW is not researched is left to the crucible's recipes.
TO CONFIRM ON THE FIRST LIVE RUN: the furnace NBT names lit_total_time and lit_time_remaining and the crafting table's slot ids (300 result, 301-309 grid) are taken from vanilla and the arcane worktable scenarios, no earlier scenario uses them on these blocks.
No COMMAND NEEDED. The contract_b folder was not opened.

## Resolution

### 2026-12-28T02:16:49Z · @conductor

Contract A for alumentum, thaumium_ingot, quicksilver, magic_tallow, zombie_brain and amber: 13 scenarios, every outlined attribute covered at its level. Dry run passes; nothing played live, as the po
