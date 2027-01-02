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

# thaumrust_3: no hit ding for a player whose frost shard hits another player

Severity low. Owner hook-engineer. hooks/src/glue/entities/projectiles.rs, strike(): nothing is sent to the shooter. EntityFrostShard:235-237 sends game event 6 (the arrow-hit sound) to a player shooter when the victim is another player. Fix: play minecraft:entity.arrow.hit_player to the shooter alone in that case.

## Resolution

### 2026-12-28T21:54:29Z · @conductor

In tc3-shards.
