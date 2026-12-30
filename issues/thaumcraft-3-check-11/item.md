---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: check the six shard tints (contract has no tint key)

All six shards share ss_core.png#178 and differ only by tint: air #FFFF7E, fire #FF3C01, water #0090FF, earth #00A000, vis #AA32FC, dull #B0B0BC (ItemShard#a:30-33, BlockCustomOreItem.colors[meta + 1]; the decimal values are in each contract's notes). The contract format documents no tint field, so six identical untinted shards might pass. Needs a tint field in contract-check or a unit test on the item models.

## Resolution

### 2026-12-28T21:15:48Z · @conductor

Question goes to the review tc3-review-things.
