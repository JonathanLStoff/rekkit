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

# thaumrust_3: aura node textures in the block atlas (aura_1, aura_2, aura_3, pure, chaos, aura_lock, sparkle)

Blocks the nodes from showing. A pipeline samples only textures/block or textures/item, and these are in textures/particle. Add to mods/thaumrust_3/asset-map.json, with the files: thaumcraft/resources/{aura_1,aura_2,aura_3,pure,chaos,aura_lock}.png -> content/assets/thaumrust_3/textures/block/<same name>.png (whole, 256x256), and textures/block/sparkle.png cut from thaumcraft/resources/particles.png: cells 16 to 19 of its 32 px cells (0,64 128x32). block/vortex.png is there already. The copies in textures/particle may then be unused. Precedent: block/wisp.png and block/wisp_core.png.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-content-loose-5.
