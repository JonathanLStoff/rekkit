---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: BlockEntityDrawContext quad with alpha

The bore's second and third vortex discs have alpha 0.8 in TileArcaneBoreRenderer:55,63; hooks render_arcane_bore.rs:219-235 draws them opaque because the quad takes no alpha.
