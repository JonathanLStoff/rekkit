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

# outline: correct devnull's pickup attribute (zeroes a matching pickup whenever a matching devnull holds the stack, the overflow is discarded, not only when all fit)

ItemDevNull#onItemPickUp sets the picked count to 0 whenever a matching devnull is found; the outline says it zeroes only when all fit

## Resolution

### 2026-12-30T00:42:39Z · @conductor

Checked in ItemDevNull#onItemPickUp and corrected in gadgets.features.json. Decision 11.
