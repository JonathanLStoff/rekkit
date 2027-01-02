---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: arcane door must drop its item when wardedStone is off

BlockArcaneDoor:317-319 drops the door from the lower half, and :20 sets hardness 15, when Config.wardedStone is false. The content is static (hardness -1, empty loot table), so that config case needs code.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

In the ticket be2-door.
