---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: set the crystal clusters' facing on placement and drop them with their support

The block JSON only declares facing (default up). Setting it to the clicked side, refusing a side that is not solid and falling with the support (BlockCrystalItem#placeBlockAt:28-29, BlockCrystal#b_:199-213) are native code, in thaumcraft-3-crystal-8. The L3 and L5 scenarios need it.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket be1-clusters.
