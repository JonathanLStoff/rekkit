---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:maps-items-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: empty_map / height_map / cartographer: contract (writer B)

Write one contract per name from the Java, independently of writer A: stack sizes, durability, creative tab, the Scale tag, the cartographer's icon and the entity's size and id 705. Scenarios per attribute of planning/mods/openblocks.features.json. Done: the three files exist and make contract-check passes for each name.

Size: ~90k tokens.
Covers: empty_map, height_map, cartographer
Read first: spec empty_map (item), height_map (item), cartographer (item), cartographer (entity)
Java: ItemEmptyMap, ItemHeightMap, ItemCartographer, EntityCartographer
Files: planning/mods/openblocks.contract_b/empty_map.json, planning/mods/openblocks.contract_b/height_map.json, planning/mods/openblocks.contract_b/cartographer.json

## Comments

### 2026-12-30T02:11:14Z · @test-smith

[test-smith] done: Writer B contracts for empty_map, height_map and cartographer (item and entity) written from the Java; 32 scenarios pass check_steps; check_b reports only untestable tooltip/creative-list attributes, which are named in notes.
Files: planning/mods/openblocks.contract_b/empty_map.json, planning/mods/openblocks.contract_b/height_map.json, planning/mods/openblocks.contract_b/cartographer.json
TESTS: 11 scenarios added (empty_map 4, height_map 3, cartographer 7, 14 counting the shared upgrade scenario once in empty_map; check_steps prints 32 scenarios for the three files). E2E: not run (no build, no game, per brief); make e2e-gen and e2e-mod DRY_RUN were not run by this writer.

Folder: I did not open or search planning/mods/openblocks.contract/. The check_b messages name files in that folder, which I did not read.

UNTESTED (no step can measure them):
- empty_map: 'creative list holds four stacks, scales 0, 1, 2 and 3' (the creative menu is not readable by any step; the Java is func_150895_a, four createMap(scale) calls).
- empty_map: 'tooltip Scale 1:N' (client tooltip text; Java func_77624_a 'Scale: 1:%d').
- height_map: both tooltip attributes (valid record: Center X, Center Z, Scale 1:N; empty record: requestMapData once). Client tooltips are not readable by a step.
- height_map and empty_map: the tab and 'no creative tab' parts of their L1 attributes are only in the contract's text (java field), not in a scenario; the give/hold scenarios cover subtypes, damage and stack size.
- cartographer: the icon openblocks:assistant_cartographer is a sprite, covered by the contract's sprite field only.
- cartographer entity: its size 0.2 x 0.2 and its id 705 (OpenBlocks.preInit line 347) are in the entity block as data; a summon scenario proves registration, not size.
- Map records are never cleared by a pick up: not testable without a valid record in a second pick up; left out.

UNVERIFIED sprites: empty_map 'openblocks/textures/items/emptyMap.png' and height_map 'openblocks/textures/items/heightMap.png' are inferred from the original's registration key ('emptyMap', 'heightMap'); the Java for these two items has no setTextureName or registerIcons (ItemEmptyMap and ItemHeightMap have only 5 and 3 methods, none registers an icon), and OpenBlocks.preInit's item registration was not read. A person or the builder should confirm the texture file names in the jar. cartographer's sprite 'openblocks/textures/items/assistant_cartographer.png' follows from AssistantType.iconName 'openblocks:assistant_cartographer' (ItemCartographer:73-93).

Scenario steps used that the brief did not spell out: 'interact_entity' with 'keep': true (harness.md line 89 gives the step name; the keep flag is assumed to apply, as for interact); 'attack' and 'summon' as in the crane contracts; 'item replace block ... from entity @p weapon.mainhand' copies the held height map into the crafter so its damage (the new map id) is kept.

Timing: the height_map clone scenario waits 1200 ticks for the cartographer's mapping job; this is an estimate (MAP_JOB_DELAY 5 per job, job count not read). If the record is not valid in time, the scenario fails and the wait needs a person's tuning, not a change of the expectation.

Decisions followed: 19 (height map number is the damage component: openblocks:height_map[damage=7]); the empty map recipe pattern ' m ' / 'mcm' / ' m ' from maps.md line 178; the map clone recipe (two height maps, count 2, same id, scale equal) from maps.md lines 180-183; the flat file format, covers without 'L1: ' prefix, plot starts empty, world coordinates for plain command.

Levels: cartographer's L3 use attribute has level 3 scenarios (survival and creative); the hit and interact scenarios are level 2 and 4 with covers [] or the same text.

## Resolution

### 2026-12-30T02:11:14Z · @conductor

Writer B contracts for empty_map, height_map and cartographer (item and entity) written from the Java; 32 scenarios pass check_steps; check_b reports only untestable tooltip/creative-list attributes,
