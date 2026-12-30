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

# thaumrust_3: the silverwood's placed feature starts with thaumrust_3:silverwood_chunk

The original rolls the greatwood only when the silverwood roll (1 in 100) failed. glue/worldgen/greatwood.rs registers the placement for both from one roll; a rarity_filter for the silverwood would let a chunk have both trees and would not leave out flat worlds.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

In the ticket og-silverwood.
