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

# thaumrust_3: other queues under glue/blocks take entries by level only, not by held chunk

Seen in a search, not traced to a failure: arcane_door, arcane_pressure_plate, crucible, infused_stone, brain_jar (gone), magic_mirror_transport and removed.rs (used by alembic) take every entry of the dimension, and infernal_furnace takes the whole CHANGES list. In a split level the first part to tick may take another region's entries and drop them. blocks/held.rs has a queue that keeps them.

## Resolution

### 2026-12-28T23:29:10Z · @conductor

In tc3-queues, tc3-odd-ends, tc3-tab-order or tc3-review-rest (2026-12-28), or already done.
