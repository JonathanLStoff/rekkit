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

# thaumrust_3: a frost shard freezes only source water, not settled flowing water

Severity medium. Owner hook-engineer. hooks/src/glue/entities/projectiles.rs, freeze(): accepts only minecraft:water at level 0. EntityFrostShard:340 tests the block id alone (amq.E, id 9), whatever its metadata, and in 1.4.7 flowing water that has settled has id 9 and keeps its level. So shards shot into a stream made ice there, and in the port they do not. The comment 'flowing water has another level' is wrong for settled water. Fix: accept minecraft:water at any level (the current game cannot tell settled from moving), still not waterlogged blocks. The spec says 'still water': correct that line too.

## Resolution

### 2026-12-28T21:54:28Z · @conductor

In tc3-shards.
