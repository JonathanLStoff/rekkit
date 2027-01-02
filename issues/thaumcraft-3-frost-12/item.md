---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: the frost_shard contract has no scenario that sees the fade of a resting shard

RenderFrostShard:27, 34 fades a shard from 50 to 200 ticks, but the scenario 'frost_shard lies on the floor and is gone after 200 ticks [b]' only counts the entity, so it passed while the fade never worked. For the test-smith, if the harness can compare photos at two ticks.

## Resolution

### 2026-12-30T02:45:18Z · @conductor

Scenario 'a frost shard at rest is whole at first, fainter near its end and leaves nothing behind' compares photos; passes.
