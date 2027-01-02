---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:og-test-sites-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Nodes, hilltop stones and mound: contract A

Write one contract file per id from the Java: for every outlined attribute at least one scenario at its level that names it in covers. World generation is tested by placing the feature, template or structure and expecting its blocks. Take every number from the spec sections and Java, never from the port. Do not read the other contract folder. For the mound use the spec section (size 19x16x19, three chests, two spawners); do not read WorldGenMound. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~140k tokens.
Covers: node_placement, hilltop_stones, burial_mound
Read first: spec Aura node placement, Hilltop stones, Burial mound
Java: ThaumcraftWorldGenerator#generateAura, WorldGenHilltopStones#a
Files: planning/mods/thaumrust_3.contract/node_placement.json, planning/mods/thaumrust_3.contract/hilltop_stones.json, planning/mods/thaumrust_3.contract/burial_mound.json

## Comments

### 2026-12-28T01:48:56Z · @test-smith

[test-smith] done: Contract A for node_placement, hilltop_stones and burial_mound: 12 scenarios, every outlined attribute covered; none played in game yet, and two (the hilltop and mound nodes) likely need a test command first.
Files: planning/mods/thaumrust_3.contract/node_placement.json, planning/mods/thaumrust_3.contract/hilltop_stones.json, planning/mods/thaumrust_3.contract/burial_mound.json
STATUS: done
TESTS: 12 scenarios added (5 + 5 + 2), not played: the port has no code for them. No Rust tests added; cargo test passes (1 existing test). make contract-check still fails for the mod as a whole (449 problems before any port exists), none of them naming these three ids.
E2E: dry-run pass; e2e-gen added nothing new.
UNTESTED / WEAK:
- The two node scenarios ('an unstable node floats over it', 'a dark node lies in it') place the feature or template with /place and then read the node. In the Java ThaumcraftWorldGenerator#generateSurface registers the node, not the generator, and the spec makes nodes at chunk_load. They fail on a right port unless /place also leads to the node. They need the first command below.
- The exact node positions (5 above the platform; 9,8,9 in the mound), the distance between two generated nodes and the node above a totem are not measured: node info gives no position. The 64-block rule is tested against a node added before the chunks are made.
- Not tested: the 250-block rules, the mound's site check, chances (1/3, 1/100, 1/75), the elemental tool in the chests, structure nodes, overworld totems. They are in facts.
- Assumed: the feature id is thaumrust_3:hilltop_stones, the template thaumrust_3:burial_mound, the wisp thaumrust_3:wisp; node info answers level, base, type in that order, as the spec lists them. The snowy, no-vines scenario rests on c() meaning snow, which the spec asks to confirm.
- The generation scenarios forceload 256 chunks at a time (the totem one 1024 in the Nether) and wait 2400 ticks a region: slow, and the wait is a guess until played.
COMMAND NEEDED: run the new-chunk step of the hilltop stones or the burial mound at a position (site check, blocks and node together).
COMMAND NEEDED: list the nodes within a range with their positions.
The other contract folder was not opened.

## Resolution

### 2026-12-28T01:48:56Z · @conductor

Contract A for node_placement, hilltop_stones and burial_mound: 12 scenarios, every outlined attribute covered; none played in game yet, and two (the hilltop and mound nodes) likely need a test comman
