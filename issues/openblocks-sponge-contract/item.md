---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:simple-sponge-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: sponge: contract (writer A)

Write one contract file per name from the Java: shape, facing, face sprites, GUI slots (none here), sprite, stack size, durability, hardness, and a scenario per attribute of planning/mods/openblocks.features.json. Done: the files exist and make contract-check passes for each name.

Size: ~50k tokens.
Covers: sponge
Read first: spec sponge
Files: planning/mods/openblocks.contract/sponge.json

## Comments

### 2026-12-30T00:45:05Z · @test-smith

[test-smith] done: sponge contract written: 6 attributes covered by 6 scenarios; contract-check reports no problems for sponge.
Files: planning/mods/openblocks.contract/sponge.json
TESTS: 6 scenarios in the contract (not run: no code yet). E2E: not run (contract-only bead). Placement scenarios use the player's 'use' on the platform, because /setblock does not call afterBlockPlaced in the Java: the scheduled tick comes from placement only. The range scenario sets area [10,10] so the 7x7x7 edges (z +3/+4) are on the plot. UNTESTED: (1) 'registered, full cube, axe harvest level 1': the cube is tested by placement and the harness's shape check; the axe harvest level cannot be read by a step; (2) 'neighbour update ... schedules nothing': a neighbour update cannot be separated from the placement schedule, so only the liquid clearing is tested; (3) the client's 20 largesmoke particles: no step can check them, a person must look; (4) the shapeless recipe (white wool + c:slime_balls) is not an outlined attribute, so no scenario. Hardness 0.0 is the Block default, since BlockSponge sets no hardness.

## Resolution

### 2026-12-30T00:45:05Z · @conductor

sponge contract written: 6 attributes covered by 6 scenarios; contract-check reports no problems for sponge.
