---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks spec: the skeleton trophy's arrow flies 1 block a tick, not 40

The Java calls setThrowableHeading(dx, 40, dz, 1.0, 6): 40 is only the direction, the speed is 1.0. The outline and the ticket say 40.

## Resolution

### 2026-12-30T10:30:11Z · @conductor

Outline corrected: speed 1.0, 40 is only the direction.
