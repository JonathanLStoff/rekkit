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

# thaumrust_3: flux event zombies can spawn inside water or lava

zombies.rs `spawn` checks light, biome and collisions but no liquid, while the original's EntityLiving.getCanSpawnHere (vanilla 1.4.7, from memory, not in the decompiled mod) also refuses a box with liquid in it. An event at a node in water can make an Angry Zombie and cost the node flux where the original does nothing. glue/flux_events.rs `fits` has a check to share. From reading the code, not seen in play.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-trades-2.
