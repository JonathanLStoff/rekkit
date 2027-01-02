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

# openblocks outline: the face the placer clicks

The spec says the use has the face direction.getOpposite(); tryPlaceItem turns it round once more (OpenModsFakePlayer.java:54), so the item sees the direction the placer looks to. The code follows the Java.

## Resolution

### 2026-12-30T09:31:10Z · @conductor

Written into the outline, checked against OpenModsFakePlayer.java:54.
