---
created: 2026-12-30
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-31
closed_by: conductor
---

# contract: 'item output face sends two stacked cobblestone ...' has the chest in the way

The items lie behind the chest and cannot reach the hopper (jjm1). Both summons at [-2, 0, 0] instead of [2, 0, 0]. Passed in jjm2 and jjm5.

## Resolution

### 2026-12-31T14:25:26Z · @conductor

Read in the contract as it stands today by the lead: both items are summoned at [-2, 0, 0]. Passed so in jjm2 and jjm5.
