---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3 spec: decide what the first press after a chunk load does on the research table

The spec says aspects and bonuses are worked out again on loading. TileResearchTable:36-49 (readFromNBT) does not set recalc, so on the server the offered aspects stay -1 and the chances 0 until a slot changes or a press ends: the first press after a load does nothing. The contract B reload scenario changes a slot first and passes either way.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
