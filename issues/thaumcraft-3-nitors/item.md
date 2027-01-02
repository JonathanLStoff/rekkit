---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-5
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: nitor's item should show its flat sprite ss_world.png#209

items/nitor.json uses model thaumrust_3:block/nitor (a small cube textured with block/nitor_all). The contract's item sprite is ss_world.png#209, now at textures/item/nitor.png but used by no item model (models/item/nitor.json does not exist). Content-author.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-content-loose-2.
