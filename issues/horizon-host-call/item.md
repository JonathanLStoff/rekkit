---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# horizon: host call to set a tameable mob's owner (living_owner is read only)

luggage_mob: the item sets the owner (the player's UUID) when it becomes a mob, and the follow task needs it

## Resolution

### 2026-12-29T22:48:50Z · @issuectl

Not a gap: a payload carries it (openblocks.names.md).

## Comments

### 2026-12-29T22:49:46Z · @conductor

Correct reason (the closing comment was for another issue): the luggage is the mod's own mob; it keeps its owner in its own state and its own follow goal reads that.
