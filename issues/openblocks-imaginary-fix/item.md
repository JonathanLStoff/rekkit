---
created: 2026-12-29
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-30
closed_by: conductor
---

# openblocks imaginary: fix item duplication by middle-click pick

policy 1: the original's TileEntityImaginary.getPickBlock gives a new item with 10 uses from a placed block; the port must give no uses (or wait for the hook above).

## Resolution

### 2026-12-30T22:03:41Z · @conductor

Middle click gives an item only in creative; in survival it only selects one the player has, so nothing is doubled. It gives what getPickBlock gives.
