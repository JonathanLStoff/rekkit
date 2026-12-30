---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: check in the game that a resting frost shard and golem dart stay put

The fix is only covered by unit tests. Repeat the photos every 2 ticks: shard summoned with Motion [0,-0.3,0.6] over a floor, a golem dart in a wall and in a floor, then take the block away and see both fall.

## Resolution

### 2026-12-29T07:22:15Z · @conductor

Photographed: shard and dart stay where they landed; the shard sinks 0.2 blocks in 200 ticks and falls when its block goes.
