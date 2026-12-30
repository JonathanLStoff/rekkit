---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:bl-contract-infused-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Infused stones: contract B

Write planning/mods/thaumrust_3.contract_b/<name>.json for air_infused_stone, fire_infused_stone, water_infused_stone, earth_infused_stone, vis_infused_stone, dull_infused_stone from the Java: shape, facing, face sprites, gui null, energy null, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Draw random growth and node changes with a raised random tick speed. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~150k tokens.
Covers: air_infused_stone, fire_infused_stone, water_infused_stone, earth_infused_stone, vis_infused_stone, dull_infused_stone
Read first: spec Infused stones
Java: BlockCustomOre:18-34, BlockCustomOre:62-104, BlockCustomOre:122-200, BlockCustomOreItem:4-4, BlockCustomOreRenderer:29-46
Files: planning/mods/thaumrust_3.contract_b/air_infused_stone.json, planning/mods/thaumrust_3.contract_b/fire_infused_stone.json, planning/mods/thaumrust_3.contract_b/water_infused_stone.json, planning/mods/thaumrust_3.contract_b/earth_infused_stone.json, planning/mods/thaumrust_3.contract_b/vis_infused_stone.json, planning/mods/thaumrust_3.contract_b/dull_infused_stone.json

## Comments

### 2026-12-28T01:16:13Z · @test-smith

[test-smith] done: Contract B for the six infused stones: fields, faces and 37 scenarios from the Java covering every outlined attribute; not yet played, since the blocks do not exist in the port.
Files: planning/mods/thaumrust_3.contract_b/air_infused_stone.json, planning/mods/thaumrust_3.contract_b/fire_infused_stone.json, planning/mods/thaumrust_3.contract_b/water_infused_stone.json, planning/mods/thaumrust_3.contract_b/earth_infused_stone.json, planning/mods/thaumrust_3.contract_b/vis_infused_stone.json, planning/mods/thaumrust_3.contract_b/dull_infused_stone.json
TESTS: 37 scenarios added (6 for each element stone, 7 for dull). None has been run in a game or seen to fail: the port has no infused stones yet. cargo test passes, but it does not read these files.
E2E: make e2e-gen added nothing; the e2e-mod dry run passes, but it was last run before the final change to the covers texts, and I did not confirm that it reads contract_b.
CONTRACT-CHECK: run on a scratch copy of the outline with only these six files (target/fleet/infused_check); all it lists for them is 'in the contract, not in the port'. Every attribute is covered at its level. contract-compare's only notes for these blocks are that B alone tests 'stall'.
INDEPENDENCE: I did not open the other copy's infused stone files. But one of my greps for step syntax (loot, fillbiome, xp, regex) ran over all of planning/mods without excluding thaumrust_3.contract, and printed matching lines without file names, so single lines from the other folder may have been among them (for example loot commands with fortune and silk touch, 'experience query @s points'). I had not yet written my scenarios then. contract-compare also showed me its notes on these blocks. Expected numbers come from the Java and the brief.
CHOICES: range is the whole base level (AuraManager#getAurasWithin), so the element-stone node stands 8 to 10 blocks off with base 20: a port using base / 4 fails. Growth uses base 10 at 165: exactly two stones, ending at 65. The biome test turns its patch into desert with fillbiome and puts plains back.
RANDOMNESS: random tick speed 1000 or 2000, with many stones, so a correct port should rarely fail by chance (my estimates, not measured). A failed run can leave the tick speed raised or blocks behind, since the clean-up steps come last.
COMMAND NEEDED: none required.
UNTESTED: overlay sprite 22, its tint and brightness 160 (the faces format takes one sprite per face; they are in each file's notes); sparkles when hit (client only, not outlined); hardness and resistance values (not outlined); the order among several nodes in range.
Generator, for corrections: target/fleet/gen_infused_b.py (not committed).

## Resolution

### 2026-12-28T01:16:13Z · @conductor

Contract B for the six infused stones: fields, faces and 37 scenarios from the Java covering every outlined attribute; not yet played, since the blocks do not exist in the port.
