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

# thaumrust_3: install jar_liquid.png and its .mcmeta in textures/block

The original's essentia (ss_world.png#18) lies in content/assets/thaumrust_3/textures/animated/, which no atlas loads, so it cannot be drawn. render_essentia.rs asks for thaumrust_3:block/jar_liquid first and falls back to tinted block/water_still until it is there; no code change is needed. Nothing refers to the textures/animated folder (flux_goo, tallow_candle, thaumometer_needle, essentia_phial_overlay, infused_stone_overlay): check whether the still copies in textures/block and textures/item should be animated too.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

Now part of tc3-art-2.
