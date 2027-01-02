---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:egg-goldenegg-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: goldenegg: contract (writer B)

Write the contract file for goldenegg from the spec and the Java: block shape (not opaque, TESR only, no model), the icon texture egg, stack size 64, the recipe (9 cells ggg / geg / ggg, g = c:ingots/gold, e = minecraft:egg, 1 result), and a scenario per attribute of planning/mods/openblocks.features.json: placement owner, the stage table with its times and chances, the float and fall lengths, the setting egg/pickBlocks, the explosion. Done: the file is valid JSON and make contract-check MOD=openblocks OWNER=test-smith is clean for goldenegg.

Size: ~80k tokens.
Covers: goldenegg
Read first: spec goldenegg, goldenegg: stages
Java: BlockGoldenEgg:6-15, TileEntityGoldenEgg:171-287
Files: planning/mods/openblocks.contract_b/goldenegg.json

## Resolution

### 2026-12-30T02:34:56Z · @conductor

No second copy: the person decided on 2026-12-29 that one Opus writer makes the rest; the file is landed and merged.
