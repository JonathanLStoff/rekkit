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

# thaumrust_3: straw golems find cactus and crops under glass more rarely than the original

Severity low, owner hook-engineer. Port: hooks/src/glue/entities/golems/harvest.rs:176, find() lowers a drawn height to Heightmap::MotionBlocking. Java: AIGotoGrownCrops.findGrownCrop:80-82 lowers it to the world's height value, which goes by light, so cactus and glass do not count (from memory of 1.4.7). With the basic core on flat ground the original hits the crop's level with 3 of 5 drawn heights; under a glass roof, or at the foot of a cactus, the port hits it with 1 of 5. Fix: from the MotionBlocking height go down past blocks that do not dampen light before taking the smaller of the two.

## Resolution

### 2026-12-28T23:29:10Z · @conductor

In tc3-queues, tc3-odd-ends, tc3-tab-order or tc3-review-rest (2026-12-28), or already done.
