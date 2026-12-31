---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# horizon: cancel or extend a dropped item's expiry (item_expire is listen only)

luggage_drop: a luggage item must never despawn on the ground; the original cancels the expiry and adds 19880127 ticks, the engine offers no way to do it

## Resolution

### 2026-12-29T22:48:50Z · @issuectl

Not a gap: a payload carries it (openblocks.names.md).

## Comments

### 2026-12-29T22:49:45Z · @conductor

Correct reason (the closing comment was for another issue): the item entity's Age is set to -32768 with entity_merge_nbt, vanilla's 'never despawns'.
