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

# thaumrust_3: arcane_door model names arcane_door_all, which does not exist

models/block/arcane_door.json is one model with arcane_door_all on every side, for both halves. It should use arcane_door_top on the upper half and arcane_door_bottom on the lower, as a door with halves, hinge and open states.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

Now part of tc3-models-b.
