---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: arcane door explosion resistance is 599.4, not 999

Severity low. Owner: content-author. Port: mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_door.json, explosion_resistance 999.0. Java: BlockArcaneDoor:19 b(999.0F) is setResistance, 999*3/5 = 599.4 as for warded stone, and the class has no getExplosionResistance override (the glass and the plate do, and are 999). The spec section 'Arcane Door block entity' says 999 too and needs the same correction, as may the door's contract.

## Resolution

### 2026-12-28T21:52:24Z · @conductor

In tc3-blocks-points.
