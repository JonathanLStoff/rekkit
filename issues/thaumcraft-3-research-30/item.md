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

# thaumrust_3: research_table_screen must register its drawing with research_table::look_with

For thaumcraft-3-research and thaumcraft-3-research-2. research_table.rs has the panel, slots, clicks and the 150 ms pause; the button's two pictures, the switch, the aspects and the tooltips come through Look { draw, tooltip }. Until then clippy reports look_with as unused.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

In the ticket be1-gui-research-table.
