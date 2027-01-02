---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: decide what shift-click does with a whole stack in the advanced stone golem

ContainerGolemStoneAdvanced#b (55-78) uses the plain merge, which puts up to 64 in one slot although EntityGolemStoneAdvanced gives its inventory a limit of 1. The outline says 'within its stack limit'; the spec names only stone, tallow and wood. The spec should say whether the port keeps this slip.

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-living.
