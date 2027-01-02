---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:gadgets-wrench-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: wrench: contract (writer A)

Write the contract from the Java: shape, facing, texture, stack size, durability, the creative tab, the recipe, the scenarios per attribute of planning/mods/openblocks.features.json for this item and the spec section wrench. Done: the file exists and make contract-check passes for wrench.

Size: ~40k tokens.
Covers: wrench
Read first: spec wrench
Files: planning/mods/openblocks.contract/wrench.json

## Comments

### 2026-12-30T00:53:21Z · @test-smith

[test-smith] done: wrench contract written (planning/mods/openblocks.contract/wrench.json): 9 scenarios covering L1 stack/registration, L3 rotation, sneak-only lever/button/chest, sneak bypass, L5 recipe; contract-check shows only the normal 'missing -> content-author' line for wrench.
Files: planning/mods/openblocks.contract/wrench.json
TESTS: n/a (writer A, contract only; no tests owned). E2E: not run (no code of the mod exists; scenarios are not played). UNTESTED: held full 3D (render only, no step shows a held item's 3D model); creative tab OpenBlocks (no step reads the creative tab); the player's swing (no step reads the swing animation); 'the exact semantics' of doesSneakBypassUse (spec says not checked). Assumptions to verify in the build: blockbreaker is SIX_DIRECTIONS and does not override getValidRotations/canRotateWithTool (OpenModsLib SIX_DIRECTIONS.calculateToolRotation returns directionToOrientation(clicked face), so facing becomes the clicked face: east in the test). Face selection relies on tp [2,0,0] + look [0,0,0] (no face parameter exists in the use step); the default north-face scenario relies on the player at z -1.5. Sneak-click on lever: asserted only that the lever keeps face=floor and facing=north (Java: rotation not possible for a vanilla lever); whether the lever toggles on a sneak click is not asserted. not_shared set to explain buildrust's wrench is a different item. Recipe scenarios use the crafter-over-chest pattern from the steps page; the six ingots are in slots 0-5 for the shaped iii/iii.

## Resolution

### 2026-12-30T00:53:21Z · @conductor

wrench contract written (planning/mods/openblocks.contract/wrench.json): 9 scenarios covering L1 stack/registration, L3 rotation, sneak-only lever/button/chest, sneak bypass, L5 recipe; contract-check
