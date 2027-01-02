---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# spec: which side of an arcane bore the casting wand refuses

The spec (Casting wand actions) says the bore does not turn to the face away from its base. ItemWandCasting:193 refuses side == baseOrientation.getOpposite(), and baseOrientation is the side clicked when placing (BlockWoodenDeviceItem:73; default UP, base found at the opposite side in TileArcaneBore:197). So the refused side is the one towards the base, and a bore standing on its base can be turned up. My scenario expects up to work; a builder following the spec text would fail it.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
