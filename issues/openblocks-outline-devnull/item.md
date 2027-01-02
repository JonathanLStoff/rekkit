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

# openblocks outline devnull: the inventory starts at y 55, not x 55

The outline says 'player's inventory from x 55'; the container puts it at (8, 55). The code follows the Java.

## Resolution

### 2026-12-30T07:39:21Z · @conductor

The inventory starts at (8, 55); outline corrected.
