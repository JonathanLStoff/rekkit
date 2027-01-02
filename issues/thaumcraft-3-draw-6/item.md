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

# thaumrust_3: draw the parchment and ink bottle in models/block/research_table_top.json

Content-author, after the two textures exist. Worked out from TileResearchTableRenderer:36-62, in the main half's pixels with the partner to the east. Parchment: up face only, from [12.19,16.16,3.48] to [21.79,16.16,13.08], turned y -15 about [16.99,16.16,8.28], uv 0,0,16,16. Ink bottle: upright, from [4.37,17.6,2.88] to [4.57,25.6,10.88], turned y +15 about [4.47,21.6,6.88], west face uv 0,0,16,16 and east face uv 16,0,0,16. crystal_core.json shows the free-angle rotation form.

## Resolution

### 2026-12-28T07:33:03Z · @conductor

Ticket tc3-research-table-top.
