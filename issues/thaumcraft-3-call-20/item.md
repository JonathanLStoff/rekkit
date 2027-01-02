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

# thaumrust_3: call glue::items::research_items from the research table and the crucible

glue/blocks/research_table.rs is empty and crucible.rs crafts nothing yet. The table needs read and written around notes::press; the crucible needs find_or_write, notes::experiment and put. Until then the 3 discovery scenarios that use the table, 2 research_notes ones and the 4 scribing_tools ones that use the crucible cannot pass.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

In the ticket be2-research-table,be1-crucible-melt.
