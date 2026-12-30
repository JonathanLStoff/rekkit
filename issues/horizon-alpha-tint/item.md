---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: alpha in the tint of BlockEntityDrawContext::quad

HandheldItemRenderer:209 draws a known aspect's icon at alpha 150 of 255. quad takes only an RGB tint and textured_quad draws nothing in the hand, so the icons on held notes are opaque and stronger than the original's. A second icon set with the alpha in the texture could be the way round, if the hand pass blends quads (not confirmed).
