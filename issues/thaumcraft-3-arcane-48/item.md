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

# thaumrust_3: arcane pressure plate test fails since arcane_pressure_plate_pressed.json changed

content/assets/thaumrust_3/models/block/arcane_pressure_plate_pressed.json was changed on 2026-12-28 at 12:17 by another writer. It has a textures block with only 'particle' and takes the six faces from its parent arcane_pressure_plate. The model looks valid, but the test (src/arcane_pressure_plate.rs:260-267) looks in the parent only when the model has no textures at all, so it reads Null for 'up'. Either the test should look up each missing face in the parent, or the json should name the six faces. Until then the stop gate fails for every agent on this mod.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

Settled since: the tests pass (2026-12-28 12:35), the contracts name the strips, the slot numbers are translated.
