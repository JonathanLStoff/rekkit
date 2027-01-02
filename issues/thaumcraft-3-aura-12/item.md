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

# thaumrust_3: aura nodes show the texels the original's alpha test leaves out

RenderEventHandler#renderAuraNodes runs with the alpha test on, so texels of alpha <= 0.1 are not drawn; glue/aura_render.rs draws them through thaumrust_3:runes as a haze. Needs a new content/assets/thaumrust_3/shaders/pipeline/node.wgsl that returns the texel times the colour, or vec4(0) when its alpha is <= 0.1, and that shader for the seven node sheets in aura_render.rs. Confirm the 0.1 limit first: it is vanilla's default from memory. Check whether the other users of runes (glow, node_sparks, render_crystals, the sparkle) need the same.

## Resolution

### 2026-12-28T22:19:14Z · @conductor

In tc3-last-points, taken into the contract, or seen in the step 8 run.
