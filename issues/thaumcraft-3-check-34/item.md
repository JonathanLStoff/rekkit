---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-8
---

# thaumrust_3: check that the bore's vortex and jar are drawn translucent

TileArcaneBoreRenderer:47-75 blends both with their texture's alpha. Not settled whether the engine blends or cuts out a mod's block entity quads and model parts; if it cuts out, the jar may hide the discs.
