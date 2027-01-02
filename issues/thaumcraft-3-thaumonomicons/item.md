---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the Thaumonomicon's item tooltips ignore advanced tooltips (F3+H)

MINOR. Owner role: hook-engineer. mods/thaumrust_3/hooks/src/glue/blocks/thaumonomicon_pages.rs, PageDraw::item_tip calls tooltip(host, false, false); the first flag is `advanced`. Java passes the player's setting (this.f.y.x) for every item tooltip, e.g. GuiResearchRecipe#drawArcaneCraftingPage:199-334. Fix: pass the client's advanced tooltip option if the engine gives it to mods; if not, file it as a horizon gap.

## Resolution

### 2026-12-28T21:32:56Z · @conductor

Contract corrected / in tc3-book-result.
