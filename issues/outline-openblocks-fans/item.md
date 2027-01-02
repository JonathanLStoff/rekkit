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

# outline openblocks: the fan's cone starts at the block's corner, not at +0.5

TileEntityFan.java:68-72 adds no 0.5 to x and z; the port follows the Java.

## Resolution

### 2026-12-30T06:15:24Z · @conductor

Checked in TileEntityFan 68-76: only the far end (getConeBaseCenter) lacks the half block, the apex has it; the port does both right; outline corrected.
