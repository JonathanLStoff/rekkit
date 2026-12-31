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

# thaumrust_3: the Thaumonomicon map must open at the research finished last

GuiResearchPopup:68-69 sets the map's lastX/lastY. When the map opens, call glue::blocks::research_popup::take_last_learnt() -> Option<[column, row]>; None means where it was closed. Until then the function is an unused-code warning.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

In the ticket be1-gui-research-map.
