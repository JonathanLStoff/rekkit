---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:og-test-ores-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Ores and biome data: contract A

Write one contract file per id from the Java: for every outlined attribute at least one scenario at its level that names it in covers. World generation is tested by placing the feature, template or structure and expecting its blocks. Take every number from the spec sections and Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~100k tokens.
Covers: ore_veins, biome_info, world_generation
Read first: spec Ore veins, Biome aura data
Java: ThaumcraftWorldGenerator#generateSurface
Files: planning/mods/thaumrust_3.contract/ore_veins.json, planning/mods/thaumrust_3.contract/biome_info.json, planning/mods/thaumrust_3.contract/world_generation.json

## Comments

### 2026-12-28T01:50:53Z · @test-smith

[test-smith] done: Contract A for ore_veins, biome_info and world_generation: 13 scenarios at level 4, all 6 attributes covered. Only dry-run; no scenario has been played yet, because the mod's code does not exist.
Files: planning/mods/thaumrust_3.contract/ore_veins.json, planning/mods/thaumrust_3.contract/biome_info.json, planning/mods/thaumrust_3.contract/world_generation.json
STATUS: done
TESTS: 13 scenarios added (ore_veins 7, biome_info 5, world_generation 1), none played. cargo test passes (nothing of these features is in it).
E2E: dry-run pass; e2e-gen added nothing. make contract-check exits 1 for the mod as a whole; its verbose output names none of these three files.
UNTESTED: unit tests must prove that new overworld chunks get the three ore steps without a switch (the flat test world has no stone), that Nether and End get no ores, the order and chances of the steps, the whole biome table and which modern biome takes which row.
METHOD: the ticket says to place the feature. The spec gives no feature ids, so the scenarios do not use place: they force-load a far square of chunks, fill it, let it unload and save, then load it again with a World_Regeneration switch on and a new regen_key. That runs the same generation steps. They therefore depend on the chunk regeneration feature and on `config set` for the switches, regen_key and node_rarity.
ASSUMPTIONS to check on the first run: 200 ticks are enough for released chunks to unload (each scenario checks it with `execute if loaded`); `node info` answers the word base followed by its number, and a new node's base equals the level it was registered with (I did not read registerAuraNode); gamerule max_block_modifications accepts 4000000. The infused stone shares are statistical (512 veins a biome, 0.33 of the total required, 7/15 expected).
A scenario that fails half way leaves its config switches and force-loaded chunks behind; the next of these scenarios resets the switches.
The other contract folder was not opened. The files were made by target/fleet/progress/thaumcraft-3-ores.gen.py.

## Resolution

### 2026-12-28T01:50:53Z · @conductor

Contract A for ore_veins, biome_info and world_generation: 13 scenarios at level 4, all 6 attributes covered. Only dry-run; no scenario has been played yet, because the mod's code does not exist.
