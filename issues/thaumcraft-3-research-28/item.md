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

# thaumrust_3: the research popup should use thaumonomicon_map::icon_item for its icon

hooks/src/glue/blocks/research_popup.rs looks up only the item the entry names, so Tin and Silver Transmutation show no icon in the popup when only thermal_expansion provides the metal. The file belongs to another ticket.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

In the ticket be2-research-table.
