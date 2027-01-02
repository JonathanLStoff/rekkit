---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# outline bear trap: immobilizeEntity sets the walked distance to zero, not the fall distance

The Java sets field_82151_R and field_70140_Q (distance walked). The outline says fall distance; the port follows the Java and leaves the fall distance.

## Resolution

### 2026-12-30T04:56:40Z · @conductor

Checked in TileEntityBearTrap lines 78-79: the walked distance is zeroed, not the fall distance; outline and redstone page corrected.
