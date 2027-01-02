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

# thaumrust_3: add minecraft:particle/flame and minecraft:particle/lava to the block atlas for the Wand of Fire

FXScorch draws the game's flame and lava sprites (index 48 and 49 of particles.png). A pipeline samples only the block and item atlases, so content/assets/minecraft/atlases/blocks.json must add both as single sources (the engine guide allows atlas files there; the exact json was not tried). That file is content, not this ticket's. Until then wand_draw shows orange embers.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-content-loose-5.
