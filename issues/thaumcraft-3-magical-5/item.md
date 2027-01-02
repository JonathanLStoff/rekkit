---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: magical flowers, trees and saplings drop queue entries that belong to another region

In mods/thaumrust_3/hooks/src/glue/blocks: magical_flowers.rs tick and magical_trees.rs mark take the whole queue (mem::take) and skip an entry whose level is not this host's or whose chunk is not loaded, so it is lost. magical_saplings.rs tick takes all entries of its dimension and skips one whose block it cannot read. Take only entries whose level and chunks this host holds (all corners for the trees), leave the rest queued, clear the flower and tree queues on server_stopped (lib.rs calls no stopped() for them), and add a unit test that an entry outside the held chunks stays queued.

## Resolution

### 2026-12-28T20:36:41Z · @conductor

Covered by tc3-region-blocks; the mod's files are new and get committed at step 9.
