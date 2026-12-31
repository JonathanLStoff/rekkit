---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-5
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: point the amber, warded and arcane wood models at the sliced textures

models/block/amber_block, amber_bricks, warded_glass and arcane_wood_block.json name block/<name>_all, and black_ and white_warded_stone.json (the two read; the other 14 colours are probably the same) name block/<colour>_warded_stone_all. None of those PNGs exist. The ticket's files are block/amber_block, amber_bricks, warded_glass, arcane_wood_block and the shared block/warded_stone, which needs a tintindex and each block's colour. warded_glass also needs block/warded_glass_frame on the edges with no warded glass beside them. Amber and warded glass pixels are partly transparent, so check the render layer. Owner: content-author.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-content-loose-2.
