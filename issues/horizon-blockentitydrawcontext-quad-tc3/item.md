---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: BlockEntityDrawContext::quad has no alpha

The bore's second and third vortex discs are drawn at alpha 0.8 in TileArcaneBoreRenderer.java:55,63; ours are opaque (hooks render_arcane_bore.rs:219-235).
