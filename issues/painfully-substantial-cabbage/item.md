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

# thaumrust_3: block queues drop entries of other regions (magical_flowers, magical_trees, magical_saplings, flux_goo)

Not owned by tc3-aura-regions. In glue/blocks: magical_flowers::tick takes all of WITHERED and skips an entry whose block it cannot read; magical_trees::mark takes all of GONE and skips one whose corners are not loaded; magical_saplings::tick and flux_goo::tick take every entry of the dimension without asking whether its chunk is loaded. flux_goo::tick also forgets a fall (is_over) when this part does not have the entity. Each must leave entries whose chunk or entity this host does not hold for the next call.

## Resolution

### 2026-12-28T23:29:10Z · @conductor

In tc3-queues, tc3-odd-ends, tc3-tab-order or tc3-review-rest (2026-12-28), or already done.
