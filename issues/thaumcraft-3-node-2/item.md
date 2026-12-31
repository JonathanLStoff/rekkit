---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: node_placement scenario 'totems of 1 to 4 on an obsidian tile in new Nether chunks (4)' expects what the original does not do

It needs at least one tile in the Nether. ThaumcraftWorldGenerator:81 takes getFirstUncoveredY - 1, one block under the floor, so the floor is in the way at :99-103 and no totem stands there, unless the open space reaches down to about y 5. The corrected spec says the same. The scenario will most likely fail; it is the test-smith's.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
