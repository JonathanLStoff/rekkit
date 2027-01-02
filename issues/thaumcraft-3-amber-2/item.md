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

# thaumrust_3: amber_block and amber_bricks still lack light opacity 3 and solid sides

BlockCosmeticOpaque:34-37 and :67-73. No block JSON property for light opacity was found (possible horizon: gap), and pack_mod.py refuses redstone_conductor although the engine is reported to have it. See-through drawing was not looked at in game. Issue thaumcraft-3-amber is closed as fixed but is not.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

In the ticket tc3-jar-sounds.
