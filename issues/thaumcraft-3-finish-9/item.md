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

# thaumrust_3: finish the checks of the research table glue

Left by the context budget: rustfmt --check of src/research_table/mod.rs and glue/blocks/research_table.rs; read use_hand.rs:98 on for what the engine does with InteractionResult::Fail when a sneaking player clicks with an empty hand; see contract-check to its end; add the learned lines to the engine reference.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

In the ticket be2-research-table.
