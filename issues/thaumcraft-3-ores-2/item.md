---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:og-test-ores-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Ores and biome data: contract B

Write one contract file per id from the Java: for every outlined attribute at least one scenario at its level that names it in covers. World generation is tested by placing the feature, template or structure and expecting its blocks. Take every number from the spec sections and Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~100k tokens.
Covers: ore_veins, biome_info, world_generation
Read first: spec Ore veins, Biome aura data
Java: ThaumcraftWorldGenerator#generateSurface
Files: planning/mods/thaumrust_3.contract_b/ore_veins.json, planning/mods/thaumrust_3.contract_b/biome_info.json, planning/mods/thaumrust_3.contract_b/world_generation.json

## Comments

### 2026-12-28T01:55:17Z · @test-smith

[test-smith] done: Contract B for ore_veins (7 scenarios), biome_info (1) and world_generation (1): all six outlined attributes have a level 4 scenario. Dry run passes; nothing has been played in the game yet.
Files: planning/mods/thaumrust_3.contract_b/ore_veins.json, planning/mods/thaumrust_3.contract_b/biome_info.json, planning/mods/thaumrust_3.contract_b/world_generation.json
STATUS: done
TESTS: 9 scenarios added, not run live (the port's worldgen does not exist), so none has been seen to fail or pass; cargo test passes; make e2e-gen: nothing new
E2E: dry-run pass (it was not checked whether the dry run reads contract_b)
UNTESTED: unit tests must show the per-chunk chances, every row of the biome table, the default of 200/air, no ores in the Nether or End, and the flat-world rule for hilltop stones (need y 85) and cinderpearl (needs a desert). Natural ore generation in a new chunk with stone needs a normal world; the harness world is superflat.
COMMAND NEEDED: make a new node at a place as world generation does (for biome_info in other biomes after /fillbiome).
ASSUMPTIONS to check on the first live run: the flat world's biome is plains; forceload remove really unloads and saves a far chunk within 200 ticks; `execute at` over many markers runs /place for each and stays silent for the ones that fail; /fill's reply reads '<n> block(s)'; the feature ids are the generation tickets' (ore_cinnabar, ore_amber, ore_infused_stone, greatwood_tree), with the per-chunk count in the placed feature, not in the feature.
DEPENDENCY: three ore scenarios (heights and tries per chunk) go through chunk regeneration and `config set`, so they fail until chunk_regeneration is built, though the ore tickets ask for all ore scenarios to pass.
DISCLOSURE: I ran java-show on WorldGenMound#a before reading the spec line 'Never read the class'. I saw only the first 30 or so placements (dirt, grass, stairs at x 0) in a cut-off preview and used none of it; the mound facts are from the spec. The other contract folder was not opened; one grep over planning/mods had its results from it filtered out. Read from issues/: the generation tickets, for the feature ids. The files were written by target/fleet/gen_ores2.py.

## Resolution

### 2026-12-28T01:55:17Z · @conductor

Contract B for ore_veins (7 scenarios), biome_info (1) and world_generation (1): all six outlined attributes have a level 4 scenario. Dry run passes; nothing has been played in the game yet.
