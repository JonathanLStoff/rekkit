---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Thaumonomicon aspect tooltips on a left infusion page can be covered by the right page

PageDraw.tip and tip_lines in hooks/src/glue/blocks/thaumonomicon_pages.rs are private, so thaumonomicon_recipes.rs draws an aspect's tooltip itself with gui_tooltip, which draws at once: the page and arrows drawn after it lie over it. Give PageDraw a pub method that sets the tip from an aspect (as crucible_page does) and call it instead of aspect_tip.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

In ticket tc3-java-screens.
