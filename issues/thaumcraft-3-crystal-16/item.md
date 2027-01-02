---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: crystal core and capacitor renderers must not draw over the resting models

Both block models already contain the crystals. A block entity renderer that also draws them moving would show them twice: hide the static crystals in the world (for example a crystal-less world model, keeping these for the items) or draw only the extras. The capacitor's cubes have tintindex 0 for a block tint source of (1, 1 - 0.8 x storedVis / 100, 1). The renderer can also draw the core's exact skewed crystals.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket be1-render-crystals.
