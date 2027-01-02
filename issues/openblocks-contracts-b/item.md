---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:base-contracts-1-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Contracts (B): gliderwing, beam, crane_engine, second set

Write one contract file per name (scenarios only) from the spec and the Java: every attribute of the name in planning/mods/openblocks.features.json gets a scenario at its level. Cover the recipe ingredients by their c: tags (a wrong ingredient must fail the craft), both mirrored shapes of gliderwing and beam, and the stack limit 64. Done: the files are valid JSON and every attribute of each name is in a scenario's covers.

Size: ~80k tokens.
Covers: gliderwing, beam, crane_engine
Read first: spec The eleven materials (one id each), Tags and vanilla names
Java: MetasGeneric:14-169
Files: planning/mods/openblocks.contract_b/gliderwing.json, planning/mods/openblocks.contract_b/beam.json, planning/mods/openblocks.contract_b/crane_engine.json

## Comments

### 2026-12-30T01:05:41Z · @test-smith

[test-smith] done: Contract_b files for gliderwing, beam and crane_engine written: sprite, max_stack 64, durability null, one level-1 registration/stack scenario per item and level-4 recipe scenarios (both mirrored shapes for gliderwing and beam, plus wrong-ingredient failures). check_b reports only 'in the contract, not in the port'.
Files: planning/mods/openblocks.contract_b/gliderwing.json, planning/mods/openblocks.contract_b/beam.json, planning/mods/openblocks.contract_b/crane_engine.json
FILES: 3 new files, JSON valid. SCENARIOS: gliderwing 4 (registration and stack 65 -> 64, shape sl/sll/lll, shape ls /lls/lll, cobblestone for rod fails); beam 5 (registration and stack, both mirrored shapes, gold ingot fails, two black dyes fail); crane_engine 3 (registration and stack, crafts with iron/stick/redstone, glowstone dust and cobblestone fail). Recipes use the vanilla crafter over a chest (crafter[orientation=down_north] at 0,1,0, chest at 0,0,0, redstone block at 1,1,0). Ingredients are the vanilla members of the tags: minecraft:stick for c:rods/wooden, minecraft:leather, minecraft:iron_ingot for c:ingots/iron, minecraft:black_dye and minecraft:yellow_dye for the dye tags, minecraft:redstone for c:dusts/redstone. Wrong-ingredient cases are glowstone dust and cobblestone (not in any tag) and gold ingot. NOT TESTABLE BY A STEP: the creative tab tabOpenBlocks part of the L1 text; it is left out of the scenario (the registration and stack parts are tested and cover the attribute). Sprite: the contract's sprite field (openblocks/textures/items/<id>.png from asset-map.json) is compared by contract-check, not by a scenario. ASSUMPTION: the stack-limit check reads the ctl inventory reply with the regex count\W+64\b, which assumes the reply names the key count; if the harness reply uses another key, the regex needs changing (the expect_item==65 part does not measure the limit alone). Writer A's folder was not opened or searched. Not run: cargo test, e2e-gen, e2e-mod DRY_RUN (test-writer contract step only; no code exists).

## Resolution

### 2026-12-30T01:05:41Z · @conductor

Contract_b files for gliderwing, beam and crane_engine written: sprite, max_stack 64, durability null, one level-1 registration/stack scenario per item and level-4 recipe scenarios (both mirrored shap
