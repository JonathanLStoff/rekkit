---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: contract warding '/fill all come back' and iron_arcane_key 'links an iron key to a door ... and another to a plate' click blocks out of reach

The harness reports 5.7 to 7.7 blocks with a reach of 4.5. Add a tp in front of each block before its interact/use: [5, 0, -0.5] before each use of the plate at [5, 0, 1] and [7, 0, -0.5] before the door at [7, 0, 1] in the first; [7, 0, -0.5] before the plate at [7, 0, 1] in the second. The blocks did come back after /fill, and the owner's wand took the stone and the glass; the plate's and the door's owner after /fill were not shown. These steps were not played.

## Resolution

### 2026-12-29T02:22:05Z · @conductor

Contract corrected; the scenarios pass.
