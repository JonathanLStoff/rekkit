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

# features.json entity_item_projectile: the water attribute says water, but the Java bounces in lava

EntityItemProjectile func_70071_h_ (decompiled line 50) tests Material.field_151587_i, which planning/mods/openblocks.names.md gives as lava (field_151586_h is water). The outline's 'a water cell bounces it up at 0.2' (two lines, 1428 and 1435) should say lava; the port follows the Java. The covers must be changed in the outline and then in both contract files.

## Resolution

### 2026-12-30T01:25:32Z · @conductor

Corrected: lava (field_151587_i), as for a vanilla item.
