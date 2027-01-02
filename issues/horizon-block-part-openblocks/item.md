---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# horizon: block-part hook for a neighbouring block changing (redstone edge without polling)

hook-find found neighbor_notify (block tells neighbours), on_neighbor_change (block entities only), level_has_neighbor_signal (host). Breaker, placer and dropper act on a rising redstone edge; the port polls the signal instead.

## Resolution

### 2026-12-29T22:32:41Z · @issuectl

Not a gap: the hook neighbor_changed (block part, server) exists; filed by mistake.
