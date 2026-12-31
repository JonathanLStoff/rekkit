---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: aspect icons in the world must shrink each frame

RenderEventHandler:142-144 takes 0.005 from tagscale every frame; hooks/src/glue/items/worn_draw.rs:47-52 and 82-87 only grow it. Icons are about 15% too large and do not grow in again after looking away. The unit test at worn_draw.rs:316 must change with the fix.

## Resolution

### 2026-12-29T08:53:45Z · @conductor

Taken up in tc3-fix-draw, tc3-fix-loot or tc3-recheck-b6.
