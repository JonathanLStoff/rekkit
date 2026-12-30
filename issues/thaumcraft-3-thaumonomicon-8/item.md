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

# thaumrust_3: Thaumonomicon aspect tooltip on a left page can be covered by the right page

The aspect and lava tooltips in glue/blocks/thaumonomicon_recipes.rs are drawn at once with gui_tooltip, and what is drawn later covers them. PageDraw in thaumonomicon_pages.rs keeps its own tooltip until both pages are drawn, but its field is private: give it a public method that sets the tooltip and use it in `tip`. Lava is not affected today, its page is on the right.

## Resolution

### 2026-12-28T16:02:43Z · @conductor

The same as another issue or ticket still open (tc3-entity-types, tc3-wire-4, tc3-content-loose-4, tc3-art-2, tc3-models-c, tc3-format, thaumcraft-3-hooks-7, contract-check-model, contract-check-reports).
