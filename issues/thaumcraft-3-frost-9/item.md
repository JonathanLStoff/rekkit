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

# thaumrust_3: frost shards fly through item frames, paintings, fireballs, primed TNT and falling blocks

Severity low. Owner hook-engineer. hooks/src/glue/entities/projectiles.rs, can_be_hit(): living things, boats, rafts, minecarts and end crystals only. EntityFrostShard:185 takes every entity whose L() (canBeCollidedWith) is true, which in 1.4.7 also covers hanging entities, large fireballs, primed TNT and falling blocks. A shard knocked a painting down and sent a ghast's fireball back. Fix: add those kinds, or use the engine's own 'pickable' test if the mod API has one.

## Resolution

### 2026-12-28T21:54:28Z · @conductor

In tc3-shards.
