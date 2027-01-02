---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:maps-items-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: empty_map / height_map / cartographer: contract (writer A)

Write one contract per name from the Java: stack sizes, durability, the creative tab (height_map has none), the NBT Scale on the empty map, the icon of the cartographer, and the entity's size, entity id 705, tracking range and spawn position. Scenarios per attribute of planning/mods/openblocks.features.json. Done: the three files exist and make contract-check passes for each name.

Size: ~90k tokens.
Covers: empty_map, height_map, cartographer
Read first: spec empty_map (item), height_map (item), cartographer (item), cartographer (entity)
Java: ItemEmptyMap, ItemHeightMap, ItemCartographer, EntityCartographer
Files: planning/mods/openblocks.contract/empty_map.json, planning/mods/openblocks.contract/height_map.json, planning/mods/openblocks.contract/cartographer.json

## Comments

### 2026-12-30T02:05:47Z · @test-smith

[test-smith] done: Writer A: contracts for empty_map (3 scenarios), height_map (3) and cartographer (item and entity, 11) written from the Java; check_steps prints 17 scenarios for these files; contract-check reports only 'in the contract, not in the port' plus 4 attributes no step can measure (see notes).
Files: planning/mods/openblocks.contract/empty_map.json, planning/mods/openblocks.contract/height_map.json, planning/mods/openblocks.contract/cartographer.json, target/fleet/progress/openblocks-empty-map.md
STATUS: done. TESTS: not applicable (test-writer mode; no build, no game, no e2e run). E2E: not run (contract only). UNTESTED (no step can measure them, named for the conductor): (1) empty_map 'creative list holds four stacks, scales 0, 1, 2 and 3': the creative menu is checked by harness stage 6 only for presence of items, not the four stacks and their Scale tags. (2) empty_map 'tooltip Scale 1:N' and height_map 'tooltip when the record is valid' and 'tooltip when the record is empty ... asks the server once': no step reads a tooltip line (stage 1 checks only declared tooltip lines). The contract-check reports these three tooltip attributes and the creative list as having no scenario. (3) cartographer entity: size 0.2 x 0.2 and 'collidable' are not read by any step (the covering summon scenario proves only the registered id 705 and that it is found); tracking range 64, update frequency 8 and velocity updates are not readable by a step (recorded in the contract's tracking_range and entity_id keys only). (4) cartographer 'a second hit does nothing': the entity is discarded after the first hit, so no step can send a second one; 'no health' is covered by the single attack (the entity is gone). (5) cartographer drop '0.5 blocks up': no step reads the item's height. (6) cartographer NBT of a spawned stack (the stack's tag carried into the entity, scenario covers creative/survival use only; the held map inserted by interact is covered by the drop scenario). (7) cartographer render: the photo scenario proves something drawn that survives reload_chunk; the body, base, arms, eye and the mapping view or label are not compared pixel by pixel here (the model and texture are the contract_drawing part, not mine). Assumptions the builder should confirm when the game runs (not checked here): position.0/1/2 are x/y/z of the 'state' step (the steps file shows only position.1 = y); `interact_entity` accepts `keep`; a ctl `command` with `item replace ... from entity @s weapon.mainhand` runs as the player; the ctl command reply for `execute if entity` contains 'Test passed'; a chest's Items[0].components holds the recipe output. The height_map clone scenario waits 1200 ticks for the cartographer's map job to finish: MapJobs.runJob (EntityCartographer.java:252-264) does one chunk per 5 ticks; a scale 0 map is 128 blocks square, 64 chunks, about 320 ticks; the 1200 is margin, not measured. The cartographer and the entity share the name 'cartographer' in the outline, so one file holds both (item keys plus entity_id, tracking_range, size). Names: every func_ name in the notes is from the decompiled source the make target printed; planning/mods/openblocks.names.md was not needed and not opened. Writer B's folder was never opened or searched. Decisions 1 to 19 were applied (decision 19: height map damage). Notes on Java: ItemEmptyMap.upgradeToMap (ItemEmptyMap.java:44-49), ItemHeightMap (ctor 14-17, tooltip 20-30), ItemCartographer (ctor 18-23, use 44-58, icon 31-35), EntityCartographer (ctor 60-73, interact 155-184, toItemStack 147-152, NBT 117-144), EntityAssistant (spawn 117-119, attacked 80-87). The recipes (map_memory plus shape, map_clone, cartographer shapeless) are from the spec's Recipes section (Config.java:764-777).

## Resolution

### 2026-12-30T02:05:47Z · @conductor

Writer A: contracts for empty_map (3 scenarios), height_map (3) and cartographer (item and entity, 11) written from the Java; check_steps prints 17 scenarios for these files; contract-check reports on
