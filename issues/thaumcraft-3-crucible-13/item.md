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

# thaumrust_3: the crucible must count the bellows beside it (+2 heat a tick each)

The L4 crucible scenarios of arcane_bellows depend on TileCrucible#getBellows, which belongs in crucible.rs. No Rust file but the bellows' own handled bellows when I searched. The bellows' state property `facing` says which block they serve.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket be1-crucible-melt.
