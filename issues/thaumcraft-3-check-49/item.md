---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: check that /summon of a magic or following item with an Item key works

special_items.rs summoned() reads Item, Age, Health, type etc. with entity.nbt for one that /summon made. If the engine drops those keys as it does the dart's damage, the item holds nothing and is discarded on its first tick. Found by reading, not seen in the game. Items the mod spawns itself are not affected.

## Resolution

### 2026-12-29T07:04:35Z · @conductor

The original has no /summon; the mod's own items keep their stack.
