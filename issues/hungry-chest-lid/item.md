---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# hungry chest: the lid does not move, its model is static

The original lid opens 0.1 a tick and snaps to 0.2 when it eats (TileChestHungryRenderer:48-51). The block model draws the closed chest; the lid (element 'lid', with 'knob', hinged at the back) needs the native side or an engine renderer.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket be1-render-devices (its text names this issue).
