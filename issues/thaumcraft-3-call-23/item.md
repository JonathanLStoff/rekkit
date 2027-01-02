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

# thaumrust_3: call derived_aspects::on_server / on_client from the crucible, the research table and the hover display

Nothing calls the look-up yet, so no item has aspects in the game and no derived_aspects scenario can pass. hooks/src/glue/blocks/crucible.rs and research_table.rs need on_server(host, stack, Bonus::With); the hover display and the screens need on_client. Skip it if those tickets already say it.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

In the ticket be2-research-table.
