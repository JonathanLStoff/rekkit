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

# thaumrust_3: the arcane door item is drawn as a cube

items/arcane_door.json points at block/arcane_door, a full cube with arcane_door_all on every side. The contract gives the item the flat sprite ss_core.png#26, now sliced to textures/item/arcane_door.png but not referenced by any item model. Content-author's files.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-content-loose-2.
