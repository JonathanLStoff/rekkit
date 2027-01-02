---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3: prove the angry zombie's and firebat's spawn lists without waiting for natural spawns

The angry zombie has weight 6 among about 500, so its overworld scenario needs 45 waves (about 3600 ticks) and can still fail by chance. A unit test of the biome lists and weights (Config.java:782 and 786, EntityBrainyZombie.java:59-62) would be certain.
