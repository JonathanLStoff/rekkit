---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-8
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: scenarios give a soul shard with damage=1024, which the game refuses

target/e2e-report/part_*/latest.log has 6 times: Malformed item: 'Item stack damage 1024 was equal to or greater than maximum: 1024'. shard_types.json (the 'an empty shard is typed by one kill ...' scenarios), shard_tiers.json, cage_filling.json and spawner_absorption.json give, hold or replace with soul_shard[damage=1024], so they start without the shard. Someone must decide how a zero-soul shard is made in a scenario (or whether the mod's maximum damage should allow it) before they are rewritten. Not changed here.

## Resolution

### 2026-12-28T22:40:59Z · @conductor

Covered by oxidized-shards-waits, point 1.
