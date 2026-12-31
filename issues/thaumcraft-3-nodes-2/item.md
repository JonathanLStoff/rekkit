---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:og-test-sites-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Nodes, hilltop stones and mound: contract B

Write one contract file per id from the Java: for every outlined attribute at least one scenario at its level that names it in covers. World generation is tested by placing the feature, template or structure and expecting its blocks. Take every number from the spec sections and Java, never from the port. Do not read the other contract folder. For the mound use the spec section (size 19x16x19, three chests, two spawners); do not read WorldGenMound. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~140k tokens.
Covers: node_placement, hilltop_stones, burial_mound
Read first: spec Aura node placement, Hilltop stones, Burial mound
Java: ThaumcraftWorldGenerator#generateAura, WorldGenHilltopStones#a
Files: planning/mods/thaumrust_3.contract_b/node_placement.json, planning/mods/thaumrust_3.contract_b/hilltop_stones.json, planning/mods/thaumrust_3.contract_b/burial_mound.json

## Comments

### 2026-12-28T01:51:40Z · @test-smith

[test-smith] done: Contract B for node_placement, hilltop_stones and burial_mound: 12 scenarios, every outlined attribute covered. Not yet played: no port code exists, and the dry run and contract-check do not read contract_b.
Files: planning/mods/thaumrust_3.contract_b/node_placement.json, planning/mods/thaumrust_3.contract_b/hilltop_stones.json, planning/mods/thaumrust_3.contract_b/burial_mound.json
STATUS: done
TESTS: 12 scenarios added (5 node_placement, 4 hilltop_stones, 3 burial_mound), none played. cargo test passes (existing test only). e2e-gen: nothing new.
E2E: dry-run pass, but its step count is the same with and without these files, so it says nothing about them. contract-check printed nothing about contract_b either. The files parse as JSON and follow the SCHEMA=1 text by eye.
UNTESTED in play, listed for unit tests in the files' notes: exact odds (1 in 23, 1 in 75, 1 in 100, 1 in 3), overworld node levels per biome, the 250-block refusals, flat worlds, the doubled dungeon roll and 1 in 10 tool of the hilltop chest, the mound's site refusals, the structure node.
COMMAND NEEDED: run the new-chunk generation (node, structure node, hilltop stones, mound) at a chosen spot with a given seed.
Assumed of the port: features `thaumrust_3:hilltop_stones` and `thaumrust_3:burial_mound` (position = first air over the ground), template `thaumrust_3:burial_mound`; a placed feature brings its node; `node info` names the type in words on one line.
Chance: the totem scenario may fail a correct port about 1 run in 100 if half the terrain is land. The node_placement scenarios need a fresh world and load up to 2700 chunks, so they are slow.
I did not run scripts/convert_mound.py (needed an approval), so there are no block counts of the mound beyond the spec's chests and spawners. I did not open the other contract folder. I read parts of scripts/e2e_probes.py and scripts/e2e_harness.py, outside the brief, to learn how save, place, ctl and expect_message work. The files were written by target/fleet/scratch/nodes2_gen.py.

## Resolution

### 2026-12-28T01:51:40Z · @conductor

Contract B for node_placement, hilltop_stones and burial_mound: 12 scenarios, every outlined attribute covered. Not yet played: no port code exists, and the dry run and contract-check do not read cont
