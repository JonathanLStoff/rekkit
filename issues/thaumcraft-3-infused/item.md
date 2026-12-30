---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:bl-contract-infused-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Infused stones: contract A

Write planning/mods/thaumrust_3.contract/<name>.json for air_infused_stone, fire_infused_stone, water_infused_stone, earth_infused_stone, vis_infused_stone, dull_infused_stone from the Java: shape, facing, face sprites, gui null, energy null, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Draw random growth and node changes with a raised random tick speed. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~150k tokens.
Covers: air_infused_stone, fire_infused_stone, water_infused_stone, earth_infused_stone, vis_infused_stone, dull_infused_stone
Read first: spec Infused stones
Java: BlockCustomOre:18-34, BlockCustomOre:62-104, BlockCustomOre:122-200, BlockCustomOreItem:4-4, BlockCustomOreRenderer:29-46
Files: planning/mods/thaumrust_3.contract/air_infused_stone.json, planning/mods/thaumrust_3.contract/fire_infused_stone.json, planning/mods/thaumrust_3.contract/water_infused_stone.json, planning/mods/thaumrust_3.contract/earth_infused_stone.json, planning/mods/thaumrust_3.contract/vis_infused_stone.json, planning/mods/thaumrust_3.contract/dull_infused_stone.json

## Comments

### 2026-12-28T01:12:16Z · @test-smith

[test-smith] done: Contract A written for the six infused stones: shape, facing, faces, gui and energy null, 5 scenarios each (30), every outlined attribute covered. Not played live: the blocks do not exist yet.
Files: planning/mods/thaumrust_3.contract/air_infused_stone.json, planning/mods/thaumrust_3.contract/fire_infused_stone.json, planning/mods/thaumrust_3.contract/water_infused_stone.json, planning/mods/thaumrust_3.contract/earth_infused_stone.json, planning/mods/thaumrust_3.contract/vis_infused_stone.json, planning/mods/thaumrust_3.contract/dull_infused_stone.json
STATUS: done
TESTS: 30 scenarios added, none played yet (blocks not in the port). cargo test: pass. e2e-gen: nothing new.
E2E: dry-run pass. contract-check VERBOSE=1: the only finding for each of the six is 'in the contract, not in the port'. test-gaps lists nothing for them.
UNTESTED: the tinted overlay (ss_world.png#22 over #17), its brightness of 160 and the sparkles when hit: no scenario step reads them, so they are in each file's notes. Hardness and resistance are in notes only; mining with a wooden pickaxe is tested. That a bare hand drops nothing is not tested.
Random ticks: the scenarios raise random_tick_speed to 4096 or 8192, count changed stones and compare the count with the node's level, then set it back to 3. If one fails midway, the speed may stay raised (or 0) for the next scenario. The chance of a false failure is worked out in each scenario's 'java' text (at worst about 1 in 1000, the check that xp varies). Speed 8192 may be slow on a weak machine.
Tolerances: drained-node gains allow up to 9 extra vis because the port regenerates depleted nodes slowly (rate not given in the spec); other level checks allow 9 (dull) or 20 (spread) for neighbouring nodes.
The other contract folder was not opened or seen. No COMMAND NEEDED.
The files were made by target/fleet/gen_infused_a.py (scratch, not part of the ticket).

## Resolution

### 2026-12-28T01:12:16Z · @conductor

Contract A written for the six infused stones: shape, facing, faces, gui and energy null, 5 scenarios each (30), every outlined attribute covered. Not played live: the blocks do not exist yet.
