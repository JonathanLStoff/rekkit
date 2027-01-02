---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:og-test-trees-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Trees and flower patches: contract A

Write one contract file per id from the Java: for every outlined attribute at least one scenario at its level that names it in covers. World generation is tested by placing the feature, template or structure and expecting its blocks. Take every number from the spec sections and Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~110k tokens.
Covers: greatwood_tree, silverwood_tree, magical_flower_patches
Read first: spec Greatwood tree, Silverwood tree, Shimmerleaf and Cinderpearl patches
Java: WorldGenGreatwoodTrees#generate, ThaumcraftWorldGenerator#generateSilverwood
Files: planning/mods/thaumrust_3.contract/greatwood_tree.json, planning/mods/thaumrust_3.contract/silverwood_tree.json, planning/mods/thaumrust_3.contract/magical_flower_patches.json

## Comments

### 2026-12-28T02:42:49Z · @test-smith

[test-smith] done: Contract A for greatwood_tree, silverwood_tree and magical_flower_patches: 12 scenarios, every outlined attribute covered. Not played: the port does not exist yet.
Files: planning/mods/thaumrust_3.contract/greatwood_tree.json, planning/mods/thaumrust_3.contract/silverwood_tree.json, planning/mods/thaumrust_3.contract/magical_flower_patches.json
STATUS: done
TESTS: 12 scenarios added (greatwood 5, silverwood 4, flowers 3), none run in the game; contract-check names no problem in these three (its 294 others are not about them); cargo test passes (1 existing test, none added).
E2E: dry-run pass; e2e-gen added nothing.
ASSUMED: the placed features are thaumrust_3:greatwood_tree (with the 1/8 spider roll), thaumrust_3:silverwood_tree (with its node and shimmerleaf) and thaumrust_3:magical_flower_patches (cinderpearl). Logs have an axis property.
UNTESTED: chances per chunk, 1/8 spider chance, scale widths, biome flag and temperature, flat worlds, each cobweb touching greatwood: unit tests. COMMAND NEEDED: the nearest node's position (node one above the silverwood base). COMMAND NEEDED: run the new-chunk step of the cinderpearl at a position (its biome test).
RANDOM: the spider scenario places up to 60 trees until one is a spider tree (0.03% to find none).
The other contract folder was not opened or searched. The generator script is target/fleet/progress/thaumcraft-3-trees-gen.py.

## Resolution

### 2026-12-28T02:42:49Z · @conductor

Contract A for greatwood_tree, silverwood_tree and magical_flower_patches: 12 scenarios, every outlined attribute covered. Not played: the port does not exist yet.
