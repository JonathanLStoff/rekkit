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

# thaumrust_3: call tree_shape from the greatwood_tree feature and the greatwood sapling

tree_shape.rs is pure and nothing calls it yet. The placed feature thaumrust_3:greatwood_tree must place generate_greatwood's result with the spawner's cave spider and the chest's dungeon loot, and the sapling must place grow(&GREATWOOD, ...) without spiders. The greatwood_tree scenarios need this. Skip if a wiring ticket already covers it.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

In the ticket og-silverwood.
