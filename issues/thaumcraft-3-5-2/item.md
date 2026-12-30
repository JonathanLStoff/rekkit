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

# thaumrust_3: 5 drawn hand mirror scenarios fail; compare with a build from before tc3-regions-rest

Four expect the thrown-back stack or mirror in the inventory and find 0; in one, 16 items stay in the slot and none come out of the mirror. No baseline was run, so this may be a regression of this ticket or older. Run: py -3 scripts/qa/try.py thaumrust_3 <NAME> "hand_mirror|hand mirror" --drawn --build <folder>; the failing run is explained by try.py --why tc3handdrawn.

## Resolution

### 2026-12-29T04:09:54Z · @conductor

Compared by tc3-regions-rest with a build from before its change: the same give-back scenarios failed there, so no regression; they were test faults and are corrected.
