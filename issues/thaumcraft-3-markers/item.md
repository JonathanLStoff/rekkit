---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be2-contract-markers1-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Markers 1 of 3: contract A

Write the contract file of each covered block from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. These differ only in colour. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~90k tokens.
Covers: white_marker, orange_marker, magenta_marker, light_blue_marker, yellow_marker, lime_marker
Read first: spec Marker block entity
Java: BlockMarker:11-46, BlockMarkerRenderer:23-39, BlockMarkerItem:4-10
Files: planning/mods/thaumrust_3.contract/white_marker.json, planning/mods/thaumrust_3.contract/orange_marker.json, planning/mods/thaumrust_3.contract/magenta_marker.json, planning/mods/thaumrust_3.contract/light_blue_marker.json, planning/mods/thaumrust_3.contract/yellow_marker.json, planning/mods/thaumrust_3.contract/lime_marker.json

## Comments

### 2026-12-28T01:28:35Z · @test-smith

[test-smith] done: Contract A of the white, orange, magenta, light blue, yellow and lime markers: every field and both attributes of each covered, 12 scenarios; contract-check asks nothing more of this copy. None has been played yet: the mod's blocks and golems do not exist.
Files: planning/mods/thaumrust_3.contract/white_marker.json, planning/mods/thaumrust_3.contract/orange_marker.json, planning/mods/thaumrust_3.contract/magenta_marker.json, planning/mods/thaumrust_3.contract/light_blue_marker.json, planning/mods/thaumrust_3.contract/yellow_marker.json, planning/mods/thaumrust_3.contract/lime_marker.json
STATUS: done
TESTS: 12 scenarios added (2 a block), not run live, so none has been seen to pass or to fail. cargo test passes (1 test, not mine; none added).
E2E: dry-run pass. e2e-gen added nothing new. contract-check still exits 1 for the mod: for these six only 'in the contract, not in the port' is left, the rest is other tickets' blocks and items. test-gaps exits 1 too, but names none of these six.
L3: mined in survival, one marker of its own colour is picked up and none of another.
L4: a stone golem set to the colour with its screen's plus button moves 16 cobblestone from its home chest to the marked chest; a nearer chest with the next colour's marker and an unmarked chest stay empty; with the marker removed 16 more are not delivered. The marker is on a different side of the chest in each file (south, north, east, west, top, under), so the six together cover all six sides, but each colour is tried on one side only. The 400 tick waits are my allowance for the walk, not a number from the Java.
UNTESTED: the tinted overlay (sprite 65), which faces has no field for (in each file's notes); the furnace rule (TileMarker: class anr only above and below; ItemGolemPlacer treats the same class as having different sides); jars and water beside a marker; hardness 2.5 and resistance 10 (in notes only). None of these is an outlined attribute of these blocks.
The L4 scenarios need stone_golem_worker, stone_golem and its screen, and pink_marker (lime's decoy), so they cannot pass before those are built.
I read parts of other files in thaumrust_3.contract (this copy) for the layout, the click_at/use face steps and the golem's saved tag names: advanced_clay_golem_worker.json, and grep lines of advanced_clay_golem.json and stone_golem.json. I did not open thaumrust_3.contract_b.
No COMMAND NEEDED.

## Resolution

### 2026-12-28T01:28:35Z · @conductor

Contract A of the white, orange, magenta, light blue, yellow and lime markers: every field and both attributes of each covered, 12 scenarios; contract-check asks nothing more of this copy. None has be
