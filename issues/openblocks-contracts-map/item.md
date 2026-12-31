---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:base-contracts-3-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Contracts (A): map_memory, assistant_base, unprepared_stencil

Write one contract file per name (scenarios only) from the spec and the Java: every attribute of the name in planning/mods/openblocks.features.json gets a scenario at its level. Recipes: craft the item from its row of the spec's table in the player's grid and check the result count. Stack size 64, creative tab listing, sprite name. Done: the files are valid JSON and every attribute of each name is in a scenario's covers.

Size: ~80k tokens.
Covers: map_memory, assistant_base, unprepared_stencil
Read first: spec The eleven materials (one id each), Tags and vanilla names
Java: MetasGeneric:14-169
Files: planning/mods/openblocks.contract/map_memory.json, planning/mods/openblocks.contract/assistant_base.json, planning/mods/openblocks.contract/unprepared_stencil.json

## Comments

### 2026-12-30T01:10:57Z · @test-smith

[test-smith] done: Contract files for map_memory, assistant_base and unprepared_stencil written: registration/stack scenario (level 1) and crafter recipe scenario (level 4) per name; contract-check shows only 'in the contract, not in the port'.
Files: planning/mods/openblocks.contract/map_memory.json, planning/mods/openblocks.contract/assistant_base.json, planning/mods/openblocks.contract/unprepared_stencil.json
TESTS: 0 (contract files only, no cargo tests). E2E: not run (no code, per brief). Each file has sprite (openblocks/textures/items/<name>.png, from MetaGeneric.registerIcon 'openblocks:<name>' in OpenModsLib openmods/item/MetaGeneric), max_stack 64 (Item default), durability null, no use. Creative tab tabOpenBlocks is written into java text only: no step can read the creative tab, so it is covered by the contract text and not measured. Recipes use the crafter-over-chest pattern from openblocks.steps.md; the 3x2 shape of assistant_base sits in slots 0-5 (top-left). Assumed reply formats not yet proven by the harness: expect_item [id, '==n'] and the inventory reply key "count" for the stack-size check. UNTESTED: none of the attributes are left without a scenario; the sprite pixels and the stack size field are checked by contract-check.

## Resolution

### 2026-12-30T01:10:57Z · @conductor

Contract files for map_memory, assistant_base and unprepared_stencil written: registration/stack scenario (level 1) and crafter recipe scenario (level 4) per name; contract-check shows only 'in the co
