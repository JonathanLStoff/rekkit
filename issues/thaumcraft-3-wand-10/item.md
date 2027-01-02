---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: wand_of_excavation and wand_of_equal_trade have no horizon item data

content-gen and contract-check list data/thaumrust_3/horizon/item/{wand_of_excavation,wand_of_equal_trade}.json as not written. They are ingredients of shovel_of_the_earthmover and hoe_of_growth, so those two recipes cannot be crafted until the wands exist.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

In the ticket it-content-world.
