---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:base-contracts-2-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Contracts (B): crane_magnet, line, map_controller, second set

Write one contract file per name (scenarios only) from the spec and the Java: every attribute of the name in planning/mods/openblocks.features.json gets a scenario at its level. Cover the recipe ingredients by their c: tags and vanilla ids (a wrong ingredient must fail the craft), the result counts of line and map_controller, and the stack limit 64. Done: the files are valid JSON and every attribute of each name is in a scenario's covers.

Size: ~80k tokens.
Covers: crane_magnet, line, map_controller
Read first: spec The eleven materials (one id each), Tags and vanilla names
Java: MetasGeneric:14-169
Files: planning/mods/openblocks.contract_b/crane_magnet.json, planning/mods/openblocks.contract_b/line.json, planning/mods/openblocks.contract_b/map_controller.json

## Comments

### 2026-12-30T01:06:20Z · @test-smith

[test-smith] done: Contract_b files for crane_magnet, line and map_controller written: sprite, max_stack 64, durability null, one level-1 registration/stack scenario per item and level-4 recipe scenarios (both mirrored shapes of crane_magnet, result counts of line (2) and map_controller (1), wrong-ingredient failures). check_b reports only 'in the contract, not in the port'.
Files: planning/mods/openblocks.contract_b/crane_magnet.json, planning/mods/openblocks.contract_b/line.json, planning/mods/openblocks.contract_b/map_controller.json
FILES: 3 new files, JSON valid. SCENARIOS: crane_magnet 4 (registration and stack 65 -> 64, shape biy/iri, shape yib/iri, red dye for black fails, gold ingot for iron fails); line 3 (registration and stack, sss/bbb/sss crafts 2 with minecraft:string and minecraft:slime_ball, cobblestone in place of a slime ball fails); map_controller 4 (registration and stack, crafts 1, iron ingot for gold fails, glowstone dust for redstone fails). Recipes use the vanilla crafter over a chest (crafter[orientation=down_north] at 0,1,0, chest at 0,0,0, redstone block at 1,1,0). Ingredients are the vanilla members of the tags: minecraft:iron_ingot, minecraft:redstone, minecraft:black_dye, minecraft:yellow_dye, minecraft:gold_ingot, minecraft:slime_ball, minecraft:string. Wrong-ingredient cases: red dye, glowstone dust, cobblestone, iron ingot (not in a tag). NOT TESTABLE BY A STEP: the creative tab tabOpenBlocks part of each L1 text; left out of the scenario (registration and stack parts cover the attribute). Sprite: the contract's sprite field (openblocks/textures/items/<id>.png from asset-map.json) is compared by contract-check, not by a scenario. ASSUMPTION: the stack-limit regex count\W+64\b on the ctl inventory reply assumes the reply names the key count; same caveat as openblocks-contracts-b. Writer A's folder was not opened or searched. Not run: cargo test, e2e-gen, e2e-mod DRY_RUN (contract step only; no code exists).

## Resolution

### 2026-12-30T01:06:20Z · @conductor

Contract_b files for crane_magnet, line and map_controller written: sprite, max_stack 64, durability null, one level-1 registration/stack scenario per item and level-4 recipe scenarios (both mirrored
