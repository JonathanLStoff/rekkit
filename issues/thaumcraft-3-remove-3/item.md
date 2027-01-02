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

# thaumrust_3: remove the empty silverwood step from the new chunk queue

The placed feature grows the tree and silverwood::tick makes the node, so Step::Silverwood in glue/worldgen/queue.rs calls a function that does nothing. Remove it there with its tests and docs, then silverwood::step. Keep the other steps' numbers, which seed their generators. Clean-up only.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

Now part of tc3-wire-4.
