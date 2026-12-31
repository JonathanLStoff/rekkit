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

# thaumrust_3: aspect icons over jars, alembics, crucibles and pickaxe finds must shrink 0.005 a frame

RenderEventHandler:142-144 shrinks tagscale every frame, so icons rest near 0.26 and grow in anew after a look away; hooks/src/glue/items/worn_draw.rs:47-52,82-87 never shrinks, so they are larger, wider spaced and grow in only once. The shrinking must also run while no block with aspects is looked at. Change the test at worn_draw.rs:316 with it.

## Resolution

### 2026-12-29T08:53:45Z · @conductor

Taken up in tc3-fix-draw, tc3-fix-loot or tc3-recheck-b6.
