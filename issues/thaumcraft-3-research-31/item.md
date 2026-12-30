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

# thaumrust_3: research_table_bonus must hand over its bonuses

glue/blocks/research_table_bonus.rs is empty. Its register must call research_table::bonuses_with; until then every bonus is 0 and the L4 scenarios (iron, gold, bookshelves, pigs, cows, villagers) cannot pass.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-wire-5.
