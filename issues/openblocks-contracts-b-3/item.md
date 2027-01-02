---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:base-contracts-3-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Contracts (B): map_memory, assistant_base, unprepared_stencil, second set

Write one contract file per name (scenarios only) from the spec and the Java: every attribute of the name in planning/mods/openblocks.features.json gets a scenario at its level. Cover the recipe ingredients by their c: tags and vanilla ids (a wrong ingredient must fail the craft: ender pearl for assistant_base, paper for unprepared_stencil), the result counts, and the stack limit 64. Done: the files are valid JSON and every attribute of each name is in a scenario's covers.

Size: ~80k tokens.
Covers: map_memory, assistant_base, unprepared_stencil
Read first: spec The eleven materials (one id each), Tags and vanilla names
Java: MetasGeneric:14-169
Files: planning/mods/openblocks.contract_b/map_memory.json, planning/mods/openblocks.contract_b/assistant_base.json, planning/mods/openblocks.contract_b/unprepared_stencil.json

## Comments

### 2026-12-30T01:10:54Z · @test-smith

[test-smith] done: Wrote contract_b files for map_memory, assistant_base and unprepared_stencil: stack-64 registration scenarios (level 1) and crafter recipe scenarios with positive and wrong-ingredient negatives (level 4); all three pass check_b.py (only the expected content-author missing lines).
Files: planning/mods/openblocks.contract_b/map_memory.json, planning/mods/openblocks.contract_b/assistant_base.json, planning/mods/openblocks.contract_b/unprepared_stencil.json
Creative tab tabOpenBlocks cannot be tested by a step (only give-by-id); the stack, registration and recipe parts are covered, the tab is part of the attribute's text and is unmeasurable. Items have no use, so no 'use' key (a use would require a level-2 scenario). Sprite is the item texture file openblocks/textures/items/<name>.png (registered by name, no sheet index). Recipe tags c:nuggets/gold, c:ingots/iron, c:dusts/redstone are tested with their vanilla members (gold_nugget, iron_ingot, redstone). Grid pattern in the crafter: row-major slots 0-8. Test-smith did not open the contract folder A.

## Resolution

### 2026-12-30T01:10:54Z · @conductor

Wrote contract_b files for map_memory, assistant_base and unprepared_stencil: stack-64 registration scenarios (level 1) and crafter recipe scenarios with positive and wrong-ingredient negatives (level
