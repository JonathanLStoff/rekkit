---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 bore: a stack that only partly fits in the inventory loses the rest

Utils#mergeItemStackIntoInventory:136-217 returns true when part of a stack fits, and TileArcaneBore#dig:247-250 then drops the remainder. Decide whether the port throws the rest out instead; no scenario pins it.

## Resolution

### 2026-12-28T21:15:19Z · @conductor

Kept as the original: the rest of a stack that only partly fits is lost.
