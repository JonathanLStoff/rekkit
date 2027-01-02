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

# thaumrust_3: crystal cluster behaviour is not wired, so its scenarios cannot pass yet

hooks/src/glue/blocks/crystal_cluster.rs registers nothing and src/crystal_cluster.rs is one line: placing on the clicked side, falling without support and the vis gift to nodes (L3-L5) are missing.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket be1-clusters.
