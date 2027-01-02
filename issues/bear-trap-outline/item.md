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

# bear_trap outline: 'past 15 ticks since opening' is wrong on the server

Java TileEntityBearTrap lines 30-36: tickSinceOpened is reset only by the sync listener, which runs on the client when flags change to open. The server counter is never reset by open() (lines 134-142), so on the server the 15 ticks count from when the block entity was created, and a mob can close a trap at once after a right-click or a lock release. The port must keep that server behaviour; the outline and the attribute text should say so.

## Resolution

### 2026-12-30T00:47:18Z · @conductor

Checked: only the client's update listener resets the counter. Outline corrected, decision 15.
