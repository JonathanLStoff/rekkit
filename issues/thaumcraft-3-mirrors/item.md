---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:lk-contract-mirrors-golems-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Mirrors and golems: contract A

Write planning/mods/thaumrust_3.contract/<id>.json for the features mirrors, golems from the Java: for every attribute the outline gives them at least one scenario at its level that names it in covers. The blocks, items and entities themselves have their own contract files: test only what the feature adds. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~140k tokens.
Covers: mirrors, golems
Read first: spec Magic mirrors, Magic Mirror block entity, Hand mirror screen, Golem screens, Golem containers
Java: ContainerHandMirror:14-156, TileMirror#transport, ContainerGolemClayAdvanced:8-82
Files: planning/mods/thaumrust_3.contract/mirrors.json, planning/mods/thaumrust_3.contract/golems.json

## Comments

### 2026-12-28T01:36:10Z · @test-smith

[test-smith] done: Contract A for mirrors (4 scenarios) and golems (14 scenarios) written from the Java; all 9 outline attributes are covered at their level. Nothing has been played in game yet.
Files: planning/mods/thaumrust_3.contract/mirrors.json, planning/mods/thaumrust_3.contract/golems.json
STATUS: done
TESTS: 18 scenarios added, none played (no live run; only the dry run). cargo test passes (1 test, not mine; I added no Rust tests).
E2E: dry-run pass; e2e-gen added nothing new.
CONTRACT CHECK: SCHEMA=1 only prints the format, it validates no file, so I ran the full make contract-check MOD=thaumrust_3: it exits 1 with 455 problems across the mod, none naming mirrors or golems. Covers texts and levels compared with the outline word for word: none missing, none extra.
UNTESTED: unloaded dimension (nothing passes, link stays); the smart tallow golem's second slot and shift-click into the advanced stone golem (see follow_ups); mirror pairing, vis cost and reload are in magic_mirror.json.
COMMAND NEEDED: read the colour name shown on hover in a golem screen.
COMMAND NEEDED: disconnect and rejoin the player (a golem must resume when its player leaves with the screen open).
ASSUMPTIONS TO WATCH ON THE FIRST LIVE RUN: the dimension scenario moves the player to the nether and builds at the patch's own x, y, z there (floor y 64 per harness.md), and needs 'thaumrust_3 node' to act in the dimension of 'execute in'; if it fails half way the player may be left in the nether. The golem scenarios read the original's saved keys Color, toggle, colors[n], Targets and GolemType. The iron guardian's players switch needs PVP on, as in the Java.
Did not open or search contract_b. Helper scripts are in target/fleet/progress (gen_mirrors_golems.py regenerates both files).

## Resolution

### 2026-12-28T01:36:10Z · @conductor

Contract A for mirrors (4 scenarios) and golems (14 scenarios) written from the Java; all 9 outline attributes are covered at their level. Nothing has been played in game yet.
