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

# thaumrust_3: golem_items.rs test still requires the cores' removed minecraft:lore

Blocks this ticket's acceptance: mods/thaumrust_3/src/items/golem_items.rs:62-68 asserts the lore in the item files, so cargo test and agent-gate fail. Delete those lines; hooks/src/glue/items/golem_cores.rs tests the line and that there is no lore.

## Resolution

### 2026-12-28T23:29:10Z · @conductor

In tc3-queues, tc3-odd-ends, tc3-tab-order or tc3-review-rest (2026-12-28), or already done.
