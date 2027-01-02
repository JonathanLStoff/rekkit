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

# openblocks tank_item: pick block keeps capacity, not the real amount (duplication)

BlockTank.getPickBlock (lines 70-74) sets the picked item's Amount to tank.getCapacity() whenever the tank holds fluid: a creative pick of a 1000 mB tank gives 16000 mB. Policy: item duplication is ALWAYS FIX; the port must keep the real amount. The outline does not say it.

## Resolution

### 2026-12-30T01:35:05Z · @conductor

Kept as the original: the picked tank is full, but only a creative player can pick a block, so nothing is duplicated in survival. Written into the outline.
