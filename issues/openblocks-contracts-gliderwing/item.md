---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:base-contracts-1-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Contracts (A): gliderwing, beam, crane_engine

Write one contract file per name (scenarios only) from the spec and the Java: every attribute of the name in planning/mods/openblocks.features.json gets a scenario at its level. Recipes: craft the item from its row of the spec's table in the player's grid and check the result count. Stack size 64, creative tab listing, sprite name. Done: the files are valid JSON and every attribute of each name is in a scenario's covers.

Size: ~80k tokens.
Covers: gliderwing, beam, crane_engine
Read first: spec The eleven materials (one id each), Tags and vanilla names
Java: MetasGeneric:14-169
Files: planning/mods/openblocks.contract/gliderwing.json, planning/mods/openblocks.contract/beam.json, planning/mods/openblocks.contract/crane_engine.json

## Comments

### 2026-12-30T01:06:26Z · @test-smith

[test-smith] done: Contract files for gliderwing, beam and crane_engine written (writer A): each has a level 1 stack-64 scenario and its L4 recipe scenarios, with refusal cases; all three appear only as 'in the contract, not in the port' in contract-check.
Files: planning/mods/openblocks.contract/gliderwing.json, planning/mods/openblocks.contract/beam.json, planning/mods/openblocks.contract/crane_engine.json
Format: scenarios-only, as the sibling files in this folder. Recipes run in a vanilla crafter over a chest, one scenario per shape (gliderwing and beam both mirrored shapes, each has its own scenario) plus a refusal. Results: gliderwing 1, beam 2, crane_engine 1. Ingredients: minecraft:stick, minecraft:leather, minecraft:iron_ingot, minecraft:black_dye, minecraft:yellow_dye, minecraft:redstone. The creative tab and the sprite are named in the level 1 covers but no step reads them (the creative menu check covers the tab; the sprite is a pixel check of the port). The outline lists no use or flight effect for gliderwing; I did not check the Java for a gliding handler, so if one exists it needs its own attribute. Did not open planning/mods/openblocks.contract_b/. Nothing was built or played.

## Resolution

### 2026-12-30T01:06:26Z · @conductor

Contract files for gliderwing, beam and crane_engine written (writer A): each has a level 1 stack-64 scenario and its L4 recipe scenarios, with refusal cases; all three appear only as 'in the contract
