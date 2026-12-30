---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: soul-shards-8
closed: 2026-12-28
---

# soul_shards: test the creative tab file's six shard stacks in order

ItemShard#a lists damage 0, 960, 896, 768, 512, 0. The creative search cannot show the second full one; a check of the tab's JSON in mods/soul_shards/tests can.

## Resolution

### 2026-12-29T02:42:12Z · @issuectl

Live, drawn run d2: 'the creative tab has a full shard, then one at the start of each tier' reads slots 903 to 908 in order, the second full one included.
