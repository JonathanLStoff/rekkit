---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:base-contracts-2-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Contracts (A): crane_magnet, line, map_controller

Write one contract file per name (scenarios only) from the spec and the Java: every attribute of the name in planning/mods/openblocks.features.json gets a scenario at its level. Recipes: craft the item from its row of the spec's table in the player's grid and check the result count (crane_magnet has two mirrored shapes). Stack size 64, creative tab listing, sprite name. Done: the files are valid JSON and every attribute of each name is in a scenario's covers.

Size: ~80k tokens.
Covers: crane_magnet, line, map_controller
Read first: spec The eleven materials (one id each), Tags and vanilla names
Java: MetasGeneric:14-169
Files: planning/mods/openblocks.contract/crane_magnet.json, planning/mods/openblocks.contract/line.json, planning/mods/openblocks.contract/map_controller.json

## Comments

### 2026-12-30T01:06:48Z · @test-smith

[test-smith] done: Contract files for crane_magnet, line and map_controller written (writer A): each has a level 1 stack-64 scenario and its L4 recipe scenarios, with refusal cases; all three appear only as 'in the contract, not in the port' in contract-check.
Files: planning/mods/openblocks.contract/crane_magnet.json, planning/mods/openblocks.contract/line.json, planning/mods/openblocks.contract/map_controller.json
Format: scenarios-only, as the sibling files. Recipes in a vanilla crafter over a chest. crane_magnet: two mirrored 3x2 shapes at the top of the grid, result 1, one scenario per shape plus a refusal (two black dyes). line: result 2, pattern plus a refusal (string in the middle row). map_controller: result 1, pattern plus a refusal (gold nugget for the gold ingot). Ingredients: minecraft:iron_ingot, redstone, black_dye, yellow_dye, string, slime_ball, gold_ingot, gold_nugget. The creative tab and sprite are named in the level 1 covers but no step reads them (the creative menu check covers the tab; the sprite is a pixel check of the port). Did not open planning/mods/openblocks.contract_b/. Nothing was built or played.

## Resolution

### 2026-12-30T01:06:48Z · @conductor

Contract files for crane_magnet, line and map_controller written (writer A): each has a level 1 stack-64 scenario and its L4 recipe scenarios, with refusal cases; all three appear only as 'in the cont
