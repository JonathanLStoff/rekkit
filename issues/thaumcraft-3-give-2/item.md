---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: give the arcane pressure plate its own item model, 2/16 thick and scaled 1.3

Low. BlockWoodenDeviceRenderer.java:56-62 draws the item 0.125 thick, scaled 1.3 and raised 0.6; items/arcane_pressure_plate.json uses the 1/16 block model with no display section of its own.

## Resolution

### 2026-12-29T08:53:45Z · @conductor

Taken up in tc3-fix-draw, tc3-fix-loot or tc3-recheck-b6.
