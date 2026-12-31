---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:bl-contract-trees-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Saplings, logs and leaves: contract A

Write planning/mods/thaumrust_3.contract/<name>.json for greatwood_sapling, silverwood_sapling, greatwood_log, silverwood_log, greatwood_leaves, silverwood_leaves from the Java: shape, facing, face sprites, gui null, energy null, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Draw random growth and node changes with a raised random tick speed. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~150k tokens.
Covers: greatwood_sapling, silverwood_sapling, greatwood_log, silverwood_log, greatwood_leaves, silverwood_leaves
Read first: spec Magical saplings, Magical logs, Magical leaves
Java: BlockCustomPlant:39-93, BlockMagicalLog:51-93, BlockMagicalLeaves:45-75, BlockMagicalLeaves:197-247, Thaumcraft#getBurnTime
Files: planning/mods/thaumrust_3.contract/greatwood_sapling.json, planning/mods/thaumrust_3.contract/silverwood_sapling.json, planning/mods/thaumrust_3.contract/greatwood_log.json, planning/mods/thaumrust_3.contract/silverwood_log.json, planning/mods/thaumrust_3.contract/greatwood_leaves.json, planning/mods/thaumrust_3.contract/silverwood_leaves.json

## Comments

### 2026-12-28T02:26:17Z · @test-smith

[test-smith] done: Contract A written for the 6 sapling, log and leaf blocks: 33 scenarios, every outlined attribute covered. Not yet played: the blocks are not built.
Files: planning/mods/thaumrust_3.contract/greatwood_sapling.json, planning/mods/thaumrust_3.contract/silverwood_sapling.json, planning/mods/thaumrust_3.contract/greatwood_log.json, planning/mods/thaumrust_3.contract/silverwood_log.json, planning/mods/thaumrust_3.contract/greatwood_leaves.json, planning/mods/thaumrust_3.contract/silverwood_leaves.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 33 contract scenarios added, none played in game (the port has no such blocks yet). cargo test passes but covers nothing of these blocks. contract-check reports only 'in the contract, not in the port' for the six.
E2E: dry-run pass. e2e-gen drafted 7 entries for these blocks; checked, minecraft:air targets removed, draft marks removed. Drafts of other blocks left alone.
UNTESTED (unit tests): exact growth and drop chances, fortune, never a spider tree over many trees, no tree from farmland, fire not spreading, foliage tint and sparkles.
ASSUMED, check at the first live run: the first number in the reply of 'node level' is the level; 'node info' prints the word pure; inline predicates take 'type' (as the loot tables here do) for the light checks; the furnace's NBT key is lit_total_time; the test patch is under open sky.
Scenarios change random_tick_speed and the time; one that fails half way leaves them changed.
The other contract folder was not opened. No COMMAND NEEDED.

## Resolution

### 2026-12-28T02:26:17Z · @conductor

Contract A written for the 6 sapling, log and leaf blocks: 33 scenarios, every outlined attribute covered. Not yet played: the blocks are not built.
