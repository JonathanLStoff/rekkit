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

# outline entity_item_projectile: water does nothing, lava bounces

The ticket says water bounce; EntityItemProjectile#func_70071_h_ line 50 asks for Material.field_151587_i, lava.

## Resolution

### 2026-12-30T10:37:42Z · @conductor

Checked in EntityItemProjectile.java:50: lava. The ticket was corrected before the code was written.
