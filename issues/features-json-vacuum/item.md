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

# features.json: vacuum hopper 'disabled does nothing' is not what the original does on contact

features.json vacuumhopper L3 'sneak plus right click with an empty hand toggles the disabled flag; disabled does nothing'. The tick is skipped when disabled (TileEntityVacuumHopper.java line 108), but BlockVacuumHopper.java lines 24-29 call onEntityCollidedWithBlock (TileEntityVacuumHopper.java 209-235), which takes an item or XP orb touching the hopper with no check of vacuumDisabled. The attribute should say a disabled hopper still takes what touches it.

## Resolution

### 2026-12-30T01:21:27Z · @conductor

Corrected: only the tick is gated, contact is not.
