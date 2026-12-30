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

# thaumrust_3: add the parchment and ink bottle to research_table_top.json (content-author, after the textures)

The ticket asks for both and the model has only the inkwell box. TileResearchTableRenderer:36-62: parchment a flat quad at 0.6 scale turned 15 degrees; ink bottle an extruded sprite, scale 0.5, thickness 0.025, turned 15 degrees. Model element rotations may only allow set angles in this engine: check 15 degrees is accepted. The blockstate already applies this model to the main half in all four directions.

## Resolution

### 2026-12-28T07:33:03Z · @conductor

Ticket tc3-research-table-top.
