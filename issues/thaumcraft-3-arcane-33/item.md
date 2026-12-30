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

# thaumrust_3: arcane_levitator model names a missing bottom texture

models/block/arcane_levitator.json has down = block/arcane_levitator_bottom, which does not exist. The contract gives the bottom the same sprite as the top (ss_core.png#80), so it should name block/arcane_levitator_top. The file is listed in thaumcraft-3-arcane-17.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

Now part of tc3-models-b.
