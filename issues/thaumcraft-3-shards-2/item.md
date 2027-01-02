---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-shards-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Shards: contract B

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~192k tokens.
Covers: air_shard, fire_shard, water_shard, earth_shard, vis_shard, dull_shard
Read first: spec Resources and shards
Java: BlockCustomOreItem:4-4
Files: planning/mods/thaumrust_3.contract_b/air_shard.json, planning/mods/thaumrust_3.contract_b/fire_shard.json, planning/mods/thaumrust_3.contract_b/water_shard.json, planning/mods/thaumrust_3.contract_b/earth_shard.json, planning/mods/thaumrust_3.contract_b/vis_shard.json, planning/mods/thaumrust_3.contract_b/dull_shard.json

## Comments

### 2026-12-28T02:28:17Z · @test-smith

[test-smith] done: Contract B for the six shards written from the Java: sprite, stack size, tint and one L4 crucible scenario each. The scenarios have not been played in a game.
Files: planning/mods/thaumrust_3.contract_b/air_shard.json, planning/mods/thaumrust_3.contract_b/fire_shard.json, planning/mods/thaumrust_3.contract_b/water_shard.json, planning/mods/thaumrust_3.contract_b/earth_shard.json, planning/mods/thaumrust_3.contract_b/vis_shard.json, planning/mods/thaumrust_3.contract_b/dull_shard.json
STATUS: done. TESTS: 6 scenarios added, NOT RUN: nobody has seen them pass or fail. cargo test passes (1 test, none added). E2E: dry-run pass, but its step count was 76096 both before and after these files existed, so it does not read contract_b and says nothing about them; the files were only checked as JSON and their covers against the outline. e2e-gen: nothing new. UNTESTED: the tint is only in notes (the schema has no key for it). INDEPENDENCE: the brief itself showed me writer A's merged item entries (sprite, max_stack, the tint notes) and the names of A's 6 scenarios. I did not open the other folder. I took every value from the Java again, but the scenario idea (cold, boiling, stack) is close to those names, so agreement between A and B is weaker evidence here. ASSUMPTION: the spec does not give the reply text of `aspect get`; the scenarios match the aspect's name followed by the amount as the next number, e.g. 'magic: 2', and 0 for an absent aspect. No COMMAND NEEDED.

## Resolution

### 2026-12-28T02:28:17Z · @conductor

Contract B for the six shards written from the Java: sprite, stack size, tint and one L4 crucible scenario each. The scenarios have not been played in a game.
