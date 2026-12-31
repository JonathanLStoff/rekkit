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

# openblocks outline: a brick comes out behind the player, not ahead

The outline says 0.75 ahead; BrickManager.java:83-89 uses yaw - pi/2, which is behind. The code follows the Java.

## Resolution

### 2026-12-30T07:39:21Z · @conductor

BrickManager.java 83-89 checked: the direction is behind the dropper; outline corrected.
