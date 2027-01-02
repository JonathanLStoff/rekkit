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

# thaumrust_3: crystal clusters should differ by place and flicker

TileCrystalRenderer:34-61,63-98 seeds angles and sizes from the position and flickers the light; ours is one still model (models/block/crystal_cluster.json). src/render/crystals.rs already does the same for the crystal core.

## Resolution

### 2026-12-29T08:22:54Z · @conductor

Taken up in a tc3-fix-* or tc3-recheck-* ticket.
