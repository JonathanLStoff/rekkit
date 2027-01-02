---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-5
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: check-mods COMPLETE=1 reports 48 missing assets outside the particle ticket

Seen in the output: block/crucible_{top,bottom,side,inner,inner_bottom,item_top}.png, block/empty_space_all.png and many block/infernal_furnace_<n>.png are named by models but absent; models/block/tallow_candle_drips_*.json lack a particle texture; frost_shard and golem_dart are in no creative tab (data/thaumrust_3/horizon/creative_tab/thaumrust_3.json). Run the check for the full list; some may already have open tickets.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Settled since, a decision already taken (no creative tab entry, as the original), or the same as another issue.
