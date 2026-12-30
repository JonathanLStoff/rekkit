---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: achingly-humdrum-wall
closed: 2026-12-28
---

# rustbm: contract ownership for shared ids

Registry and carriers/contraption both list the same blocks and items (spikes, glass, minecarts, grenades, entities); decide one owner per id, then add contract tickets for the rest.

## Resolution

### 2026-12-28T08:14:50Z · @issuectl

The slice that reads the class owns the contract; registry's duplicates dropped.
