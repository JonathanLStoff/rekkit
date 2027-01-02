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

# openblocks outline: xp orb targeting and bounce

The outline speaks of the xp_orb_targeting hook on the vanilla orb, but the contract needs its own entity type. It also says the orb bounces: the original multiplies vy by -0.9 after the collision has set it to 0, so it does not.

## Resolution

### 2026-12-30T06:17:25Z · @conductor

Checked in EntityXPOrbNoFly lines 44-61: vy is already 0 after the move, so no bounce; outline and XP page corrected, and they name the port's own entity type.
