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

# thaumrust_3: a resting frost shard does not fade out

Severity low. Owner hook-engineer. hooks/src/glue/entities/projectiles.rs, Crystals::submit and crystal(): drawn in plain 0xFF_FFFF. RenderFrostShard:18-19,27,34 blends with alpha (200 - ticksInGround) / 150, so from 50 to 200 ticks at rest the shard fades to nothing. The port only sinks it, then it vanishes at once. Fix: pass that alpha, at most 1, on a translucent texture. Not checked: whether draw.cube takes an alpha; the falling goo uses 0xCCFF_FFFF on a force_translucent model, which would be another way.

## Resolution

### 2026-12-28T21:54:29Z · @conductor

In tc3-shards.
