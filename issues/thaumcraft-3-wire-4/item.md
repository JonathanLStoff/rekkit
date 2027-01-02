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

# thaumrust_3: wire the silverwood into the sapling and the placed feature thaumrust_3:silverwood_tree

The domain is complete but this ticket adds no caller. The sapling should call tree_shape::grow with silverwood::SILVERWOOD. The placed feature should call silverwood::generate_silverwood, put the logs, leaves and shimmerleaf, and register the returned pure node. flower_ground must be true for grass and sand only, not dirt (WorldGenCustomFlowers#a:19). The contract's silverwood scenarios depend on this.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

In the ticket og-silverwood.
