---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be2-contract-markers1-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Markers 1 of 3: contract B

Write the contract file of each covered block from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. These differ only in colour. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~90k tokens.
Covers: white_marker, orange_marker, magenta_marker, light_blue_marker, yellow_marker, lime_marker
Read first: spec Marker block entity
Java: BlockMarker:11-46, BlockMarkerRenderer:23-39, BlockMarkerItem:4-10
Files: planning/mods/thaumrust_3.contract_b/white_marker.json, planning/mods/thaumrust_3.contract_b/orange_marker.json, planning/mods/thaumrust_3.contract_b/magenta_marker.json, planning/mods/thaumrust_3.contract_b/light_blue_marker.json, planning/mods/thaumrust_3.contract_b/yellow_marker.json, planning/mods/thaumrust_3.contract_b/lime_marker.json

## Comments

### 2026-12-28T01:27:26Z · @test-smith

[test-smith] done: Contract B written for the white, orange, magenta, light blue, yellow and lime markers: every field and both attributes of each covered, 13 scenarios. None has been played live, since the blocks do not exist yet.
Files: planning/mods/thaumrust_3.contract_b/white_marker.json, planning/mods/thaumrust_3.contract_b/orange_marker.json, planning/mods/thaumrust_3.contract_b/magenta_marker.json, planning/mods/thaumrust_3.contract_b/light_blue_marker.json, planning/mods/thaumrust_3.contract_b/yellow_marker.json, planning/mods/thaumrust_3.contract_b/lime_marker.json
STATUS: done
TESTS: 13 scenarios added (2 per marker, 3 for white), 0 played: the port has no marker and no golem yet. cargo test passes (1 existing test, none added).
E2E: dry-run pass; e2e-gen added nothing. Neither reads contract_b as far as the output shows (the step count was the same before and after the files existed), so they do not validate these scenarios.
CONTRACT-CHECK: make contract-check does not read contract_b, so I merged the six files into a scratch copy of the outline and ran contract_check.py --contract on it. For these six blocks only 'in the contract, not in the port' is left. `covers` must be the attribute's text without its 'L3: ' / 'L4: ' prefix: with the prefix the checker counted them as untested.
SCENARIOS: L3 mines the marker in survival and expects one of its own colour and none of the next colour. L4 puts a stone golem on a home barrel, sets its colour on its screen (meta + 1 clicks of the plus arrow from 'any'), and expects 16 cobblestone in the barrel beside its own colour's marker, none in a nearer barrel beside the next colour's marker, none in an unmarked barrel, and no further delivery once the marker is removed. White only: a furnace is marked from above and not from its side (TileMarker#getAdjacentContainers, a < 2); the spec's 'class anr: confirm which' reads as the furnace, from the spec's own golem placer text beside ItemGolemPlacer#onItemUseFirst.
TO CONFIRM ON THE FIRST LIVE RUN: the 600 tick delivery wait is my allowance, not a number from the Java; the key name 'escape' to close the screen and the break step in survival are not confirmed by the harness notes I read.
DEPENDS ON: the L4 scenarios need stone_golem_worker, the stone_golem entity and its colour screen, so they cannot pass until those are built.
COMMAND NEEDED: none.
OTHER COPY: not opened or seen. One content search over planning/mods had a file name filter (thaumrust_3*.json) and returned nothing.
UNTESTED: the marker's jar and water lists (not outlined attributes of the marker; the tallow golem's attributes use them); hardness 2.5, resistance 10 and the tinted overlay sprite 65 are recorded in notes only, as the contract format has no field for them.

## Resolution

### 2026-12-28T01:27:26Z · @conductor

Contract B written for the white, orange, magenta, light blue, yellow and lime markers: every field and both attributes of each covered, 13 scenarios. None has been played live, since the blocks do no
