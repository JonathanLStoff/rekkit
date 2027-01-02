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

# thaumrust_3: bellows break particles should be ss_core.png #68

BlockWoodenDevice:43-50 gives icon 68; no such texture is in the port, so models/block/arcane_bellows.json uses the whole bellows sheet as its particle. Add the sprite, then point the model's particle at it.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-wire-2.
