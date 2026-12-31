---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: a crystal capacitor broken in creative mode probably drops nothing

Severity low, decide whether to keep. Owner: hook-engineer. Port: the capacitor's drop comes only from content/data/thaumrust_3/loot_table/blocks/crystal_capacitor.json, which vanilla does not roll for a creative player. Java: BlockCrystal:171-187 drops the item from breakBlock, with its vis if it has any, whatever removed the block, and getBlockDropped gives nothing for it. So in the original a creative player gets it back with its vis. Reasoned from the code and vanilla's rule, not tried in the game. Fix: drop it from the block's removal, or record the difference in the spec as accepted.

## Resolution

### 2026-12-28T21:32:49Z · @conductor

In tc3-goo-sparkles.
