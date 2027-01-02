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

# openblocks tank_item contract: the plain tank is placed beside a full one

It then rightly takes half (8000 mB each, TileEntityTank.tryBalanceNeighbors), so it is not Empty. Place the second tank two blocks away. Not played that way yet.

## Resolution

### 2026-12-30T22:03:40Z · @conductor

The plain tank stands two blocks from the full one now; passed in xq1.
