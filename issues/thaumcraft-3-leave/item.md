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

# thaumrust_3: leave the crystal core's resting model out of the world

The renderer draws all of the core, so the resting crystals now show as well. Add "render_shape": "ENTITYBLOCK_ANIMATED" to mods/thaumrust_3/content/data/thaumrust_3/horizon/block/crystal_core.json (horizon docs content-mods.md:297; check there whether it belongs inside "properties"). Keep models/block/crystal_core.json: the item uses it.

## Resolution

### 2026-12-28T06:50:48Z · @conductor

In the text of the ticket that does it.
