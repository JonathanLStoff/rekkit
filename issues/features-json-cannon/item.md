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

# features.json cannon: 'the speed is clamped to 0..6.0 ...' is a port guard, not a Java fact

TileEntityCannon setTarget (lines 183-204) and TileEntityCannonLogic.calculateTrajectory (lines 249-263) have no clamp. The largest aim speed is about 5.95 (target 127 blocks straight below), so the guard never binds on an aim. The outline should mark it as a port guard like the 128-block limit.

## Resolution

### 2026-12-30T01:25:32Z · @conductor

Corrected: the attribute now says it is the port's own guard on input.
