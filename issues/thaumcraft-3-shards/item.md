---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-shards-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Shards: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~192k tokens.
Covers: air_shard, fire_shard, water_shard, earth_shard, vis_shard, dull_shard
Read first: spec Resources and shards
Java: BlockCustomOreItem:4-4
Files: planning/mods/thaumrust_3.contract/air_shard.json, planning/mods/thaumrust_3.contract/fire_shard.json, planning/mods/thaumrust_3.contract/water_shard.json, planning/mods/thaumrust_3.contract/earth_shard.json, planning/mods/thaumrust_3.contract/vis_shard.json, planning/mods/thaumrust_3.contract/dull_shard.json

## Comments

### 2026-12-28T02:24:40Z · @test-smith

[test-smith] done: Contract A for the six shards: sprite, stack size and one level 4 crucible scenario each, from the Java. Not run live: the port has no shards yet.
Files: planning/mods/thaumrust_3.contract/air_shard.json, planning/mods/thaumrust_3.contract/fire_shard.json, planning/mods/thaumrust_3.contract/water_shard.json, planning/mods/thaumrust_3.contract/earth_shard.json, planning/mods/thaumrust_3.contract/vis_shard.json, planning/mods/thaumrust_3.contract/dull_shard.json
STATUS: done. TESTS: 6 contract scenarios added, none played (the port has no shards or crucible yet); cargo test passes (1 existing test). E2E: dry-run pass; e2e-gen added nothing new. contract-check reports only 'in the contract, not in the port' for the six shards, as expected before the build. Each scenario: the shard rests in a cold, water-filled crucible and gives nothing; after fire is lit under it, it melts into exactly its Config:2064-2077 amounts, with the other shards' aspects read as 0; then a stack of 3 brings every amount to 4 times. The scenarios assume `aspect get` answers 0 for an aspect the crucible does not hold, and that the first number in its reply is the amount; the spec does not say so. UNTESTED: the tint of each shard (BlockCustomOreItem.colors[meta + 1]) has no contract key that I found in the format, so it is only in each file's notes. No COMMAND NEEDED. I never opened the contract_b folder. In the A folder I read parts of arcane_bellows.json and alumentum.json for format, and saw grep lines from others. Helper script left at target/fleet/gen_shards.py.

## Resolution

### 2026-12-28T02:24:40Z · @conductor

Contract A for the six shards: sprite, stack size and one level 4 crucible scenario each, from the Java. Not run live: the port has no shards yet.
