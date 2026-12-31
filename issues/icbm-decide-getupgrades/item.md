---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: achingly-humdrum-wall
closed: 2026-12-28
---

# rustbm: decide getUpgrades loop bug (upgrades never counted)

TileEntityTurretPlatform.getUpgrades loops for (i = 12; i < 4; i++), so upgrade modifiers never count; the port keeps it as written, the conductor must choose fix or keep.

## Resolution

### 2026-12-28T08:16:59Z · @issuectl

Kept as the Java: upgrade slots exist but never count.
