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

# thaumrust_3: add beam.png and beam1.png for the crystal core's beams

The core's beams are not drawn without them. Copy assets/decompiled/Thaumcraft/thaumcraft/resources/beam.png and beam1.png (32x32) whole to mods/thaumrust_3/content/assets/thaumrust_3/textures/block/beam.png and beam1.png, and add them to asset-map.json. They must be in textures/block: a pipeline samples only the block and item atlases. No code change is needed. Content is not this role's.

## Resolution

### 2026-12-28T06:50:48Z · @conductor

In the text of the ticket that does it.
