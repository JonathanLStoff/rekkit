---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks outline: the placer does not empty a bucket

block_placer's attribute and spec text say 'a bucket empties'; OpenModsFakePlayer.java:49-75 never calls the item's use in the air. If the user wants buckets to work all the same, that is a decision: it is one more PlayerAction::UseItem in hooks/src/world/block_placer.rs.

## Resolution

### 2026-12-30T09:31:10Z · @conductor

Written into the outline and the contract's attribute.
