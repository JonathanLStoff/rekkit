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

# thaumrust_3: the spec says arcane door pages are stamped NERFED, the original never does it

planning/mods/thaumrust_3.md, 'Thaumonomicon recipe pages'. GuiResearchRecipe.java:322 asks for ARCANEDOOR only in drawArcaneCraftingPage; the door's page is infusioncrafting and drawInfusionCraftingPage has no stamp. The spec sentence should name warded stone and glass only.

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-craft.
