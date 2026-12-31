---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_a-sky-renders
- mod:mystcraft
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@mystcraft-client-effects', '@mystcraft-contracts-sky', '@mystcraft-contracts-b-23']
---

# mystcraft: Sky and lightning renders: rainbow, star fissure, advanced bolt

Port the three sky and bolt renders. Done: rainbow shows only with its symbol; bolt color follows the gradient.

Size: ~110k tokens.
Covers: render_lightning_bolt, render_rainbow, render_star_fissure
Read first: spec Client
Java: RenderRainbow#doRenderRainbow, RenderLightningBoltAdv#doRenderLightningBolt, RenderStarFissure#drawTopFace
Files: mods/mystcraft/src/client/render_sky.rs
