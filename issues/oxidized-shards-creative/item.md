---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-4
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: creative tab lists soul_shard with damage 0 twice

In creative_tab/soul_shards.json, lines 8 and 13 are the same entry (soul_shard, minecraft:damage 0). Not compared with the Java; the ticket says the contents stay. Check whether one is meant to be another state or should go.

## Resolution

### 2026-12-28T19:43:34Z · @conductor

Compared by parity check b: the original's list has it twice (damage 0, 960, 896, 768, 512, 0).
