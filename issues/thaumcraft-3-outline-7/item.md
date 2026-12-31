---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3 outline: the drops of the crystal core and capacitor have no attribute

BlockCrystal#getBlockDropped gives a nether star and 20 shards for the core; BlockCrystal:171-187 and BlockCrystalItem:32-37 keep the capacitor's vis on its item. The outline names neither, so they do not block a port that lacks them.
