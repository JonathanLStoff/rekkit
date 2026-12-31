---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:og-test-trees-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Trees and flower patches: contract B

Write one contract file per id from the Java: for every outlined attribute at least one scenario at its level that names it in covers. World generation is tested by placing the feature, template or structure and expecting its blocks. Take every number from the spec sections and Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~110k tokens.
Covers: greatwood_tree, silverwood_tree, magical_flower_patches
Read first: spec Greatwood tree, Silverwood tree, Shimmerleaf and Cinderpearl patches
Java: WorldGenGreatwoodTrees#generate, ThaumcraftWorldGenerator#generateSilverwood
Files: planning/mods/thaumrust_3.contract_b/greatwood_tree.json, planning/mods/thaumrust_3.contract_b/silverwood_tree.json, planning/mods/thaumrust_3.contract_b/magical_flower_patches.json

## Comments

### 2026-12-28T02:43:31Z · @test-smith

[test-smith] done: Contract B for greatwood_tree, silverwood_tree and magical_flower_patches: 11 scenarios, all 6 outlined attributes covered. None has been played: no game run yet.
Files: planning/mods/thaumrust_3.contract_b/greatwood_tree.json, planning/mods/thaumrust_3.contract_b/silverwood_tree.json, planning/mods/thaumrust_3.contract_b/magical_flower_patches.json
STATUS: done. TESTS: 11 scenarios added (greatwood 5, silverwood 4, flowers 2), none played or seen to fail. cargo test: pass, but it does not touch these files. E2E: dry-run pass and e2e-gen added nothing; the dry-run report names no scenario of these files, so it is not evidence that they were read. The covers texts were compared with the outline by eye. contract-check could not be pointed at contract_b (its --contract looked for an outline and stopped), so the format was only matched to other contract_b files. The other writer's folder was not opened. UNTESTED in play, for unit tests: chances per chunk (silverwood 1 in 100, greatwood 1 in 20 of the rest, cinderpearl 1 in 30); the biome's silverwood flag; cinderpearl's sand top and temperature over 1.0; no cinderpearl on flat worlds; the silverwood node's exact place, one above the base (node commands answer for the nearest node); that each cobweb touched leaves or logs when put; flowers up to 3 above or below the origin. READ FROM THE SPEC, not the Java: height limits (8 and 5), density, slopes and first scale width, because java-show does not print the classes' fields. CHOICES TO SETTLE AT THE COMPARE: the spider tree's chest is expected to carry the loot table minecraft:chests/simple_dungeon (the Java fills it from DungeonHooks); the feature magical_flower_patches is taken to be the Cinderpearl patch and to place on sand in any biome, since the Java asks the biome in the generator. HARNESS ASSUMPTIONS, unproven: a ctl step without expect does not fail when the game refuses the command (used for refused trees, empty fills, and 'execute unless block' once the spider tree stands). CHANCE: the spider scenario places up to 61 trees on one spot and misses once in about 3000 runs. The files were made by target/fleet/progress/gen_trees_b.py. No COMMAND NEEDED.

## Resolution

### 2026-12-28T02:43:31Z · @conductor

Contract B for greatwood_tree, silverwood_tree and magical_flower_patches: 11 scenarios, all 6 outlined attributes covered. None has been played: no game run yet.
