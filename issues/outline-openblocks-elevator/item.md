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

# outline openblocks: elevator head room is the mean edge length of the box, not its height

The outline says a collision box height below 0.7. ElevatorActionHandler.java:31 calls func_72320_b, which I know as getAverageEdgeLength (mean of the three edges); I did not check that name against a mapping file. By it a slab blocks and a carpet does not; the port does that.

## Resolution

### 2026-12-30T06:15:24Z · @conductor

func_72320_b is the mean edge length: a carpet (0.69) passes, a slab (0.83) does not; outline and transport page corrected.
