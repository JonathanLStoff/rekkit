---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# Infused stone hit sparkles fall with gravity 0.2, the original has 0.1

UtilsFX#infusedStoneSparkle:67 sets gravity 0.1. The glue uses particle_light::block_sparkle, which has 0.2 fixed (right for UtilsFX#blockSparkle:34); all else is the same. Give block_sparkle in mods/thaumrust_3/hooks/src/glue/client/particle_light.rs a gravity parameter, or add a second maker, and pass 0.1 from Stone::add_hit_effects in glue/blocks/infused_stone.rs. That file belongs to another ticket.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Now part of tc3-wire-3.
