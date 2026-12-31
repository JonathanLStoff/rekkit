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

# thaumrust_3: a frost shard whose block goes hangs still for a tick and loses its last speed

Severity low, hardly visible. Owner hook-engineer. hooks/src/glue/entities/projectiles.rs, lie(): sets the velocity to 0 and flown to false when the block under it changes, so it starts from rest with one tick without gravity. EntityFrostShard:152-157 keeps the last step times a random 0 to 0.2 on each axis. Fix: keep the landing step in Shard and scale it by three draws times 0.2 on coming loose.

## Resolution

### 2026-12-28T21:54:28Z · @conductor

In tc3-shards.
