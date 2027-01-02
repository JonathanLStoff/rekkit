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

# thaumrust_3: research_table_bonus must register with research_table::bonuses_with

The hooks crate warns that bonuses_with is never used (hooks/src/glue/blocks/research_table.rs:65), so the surroundings add no bonus to the offered aspects yet and the L4 bonus scenarios cannot pass.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-wire-5.
