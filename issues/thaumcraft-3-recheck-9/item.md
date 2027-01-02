---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: recheck: block models, altar glow, magic item rays, aspect icons and tooltips

tc3-recheck-b4 ran out of context before these: alembic, table and research table models against ModelAlembic, ModelTable, ModelResearchTable and their renderers' turns; BlockInfusionWorkbenchRenderer:23-33; RenderSpecialItem:18-79 and RenderFollowingItem; RenderGolemBase:80-103; UtilsFX.drawTag; GUITicker:285-407; tooltips other than the golem item's; player inventory rows of the altar, research table and golem screens; advanced stone golem slots.

## Resolution

### 2026-12-29T08:53:45Z · @conductor

Taken up in tc3-fix-draw, tc3-fix-loot or tc3-recheck-b6.
