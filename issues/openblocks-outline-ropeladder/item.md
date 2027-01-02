---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks outline: ropeladder attributes duplicated

planning/mods/openblocks.features.json lists 'L3: climbable from every side (isLadder always true)' and 'L3: climbable from every side (is_ladder always true)', and 'L4: placing on a surface places more ropeladders...' twice (one with 'stops at the world bottom and at the depth bound'). The Java has one isLadder (BlockRopeLadder.java 45-47) and one afterBlockPlaced loop (lines 115-144). Merge the duplicates; the contract covers both texts for now.

## Resolution

### 2026-12-30T00:47:19Z · @conductor

Already removed with the 62 old wordings.
