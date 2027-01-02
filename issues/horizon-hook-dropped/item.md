---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# horizon: hook for a dropped item entering the level (EntityJoinWorldEvent for items)

luggage_drop: a luggage item with a tag must be made invulnerable as it joins the world; no join hook was found by make hook-find

## Resolution

### 2026-12-29T22:48:50Z · @issuectl

Not a gap: a payload carries it (openblocks.names.md).

## Comments

### 2026-12-29T22:49:46Z · @conductor

Correct reason (the closing comment was for another issue): entity_join_level is asked for every entity, items too; then entity_set_invulnerable.
