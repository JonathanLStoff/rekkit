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

# thaumrust_3: research_table_bonus must register its function with research_table::bonuses_with

For thaumcraft-3-research-5. Until its register calls it every bonus is 0, the L4 bonus scenarios cannot pass and clippy of the hooks crate reports bonuses_with as unused.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

In the ticket be2-research-bonus.
