---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:lk-contract-mirrors-golems-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Mirrors and golems: contract B

Write planning/mods/thaumrust_3.contract_b/<id>.json for the features mirrors, golems from the Java: for every attribute the outline gives them at least one scenario at its level that names it in covers. The blocks, items and entities themselves have their own contract files: test only what the feature adds. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~140k tokens.
Covers: mirrors, golems
Read first: spec Magic mirrors, Magic Mirror block entity, Hand mirror screen, Golem screens, Golem containers
Java: ContainerHandMirror:14-156, TileMirror#transport, ContainerGolemClayAdvanced:8-82
Files: planning/mods/thaumrust_3.contract_b/mirrors.json, planning/mods/thaumrust_3.contract_b/golems.json

## Comments

### 2026-12-28T01:41:24Z · @test-smith

[test-smith] done: Contract B for golems (21 scenarios) and mirrors (5 scenarios) written from the Java; every attribute is covered at its level. None has been played in the game yet.
Files: planning/mods/thaumrust_3.contract_b/golems.json, planning/mods/thaumrust_3.contract_b/mirrors.json
STATUS: done
TESTS: 26 scenarios added, written only, not run live. cargo test passes, but it has 1 test for this mod and does not exercise these files. contract-check OWNER=test-smith passes; I did not confirm that it or the dry run reads contract_b, so I also checked my two files with a small script: every outline attribute covered at its level, no unknown step key, no unsaved variable.
E2E: dry-run pass; e2e-gen added nothing.
INDEPENDENCE: my brief printed the names of 18 scenarios in the other contract (section 'What the outline and contract say about it'), so I saw those titles, some with numbers (an eighth in vis, 64, one item a slot). I did not open that folder. Every number here was taken from the Java, but the choice of scenarios may have been influenced, so agreement between the two contracts proves less than usual.
ASSUMPTIONS: colours, amount switch and targets are read under the original's NBT names (Color, toggle, colors, Targets); if the port saves them under other names these scenarios fail for that reason. The nether scenario assumes the 'use' step works at absolute coordinates while the player is in the nether, 160 blocks above the patch. The players check needs PvP on.
COMMAND NEEDED: disconnect and rejoin the player.
COMMAND NEEDED: unload a dimension.
UNTESTED: a golem resuming after a disconnect with its screen open (no step disconnects; moving the player out of reach is tested instead); a pair whose other dimension is not loaded (no command); the smart tallow golem's second slot (the original never offers that golem and its inventory has only one slot, EntityGolemTallow:32); shift-clicking a whole stack into the advanced stone golem (see follow_up); click sounds, hover names and swatch tints (no step reads them).
HELPERS: target/fleet/gen_mirrors2.py wrote both files, target/fleet/check_mirrors2.py checked them.

## Resolution

### 2026-12-28T01:41:24Z · @conductor

Contract B for golems (21 scenarios) and mirrors (5 scenarios) written from the Java; every attribute is covered at its level. None has been played in the game yet.
