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

# thaumrust_3: block textures for the research table's parchment and ink bottle (asset-smith)

TileResearchTableRenderer:36-62 draws thaumcraft/resources/parchment.png and ss_core.png sprite 159 on the table. textures/block has neither; a parchment.png exists only under textures/gui. Suggested names: block/research_parchment.png and block/research_ink_bottle.png.

## Resolution

### 2026-12-28T07:33:03Z · @conductor

Ticket tc3-research-table-top.
