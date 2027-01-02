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

# thaumrust_3: spec says an ingredient opens only a finished research, the Java opens any

planning/mods/thaumrust_3.md, Thaumonomicon recipe pages: 'if another finished research makes it'. GuiResearchRecipe.java:275-279 and 870-875 check no completion. The port follows the Java; correct the spec, or decide otherwise and filter in PageDraw::ingredient.

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-craft.
