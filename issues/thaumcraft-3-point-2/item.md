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

# thaumrust_3: point the arcane stone, infusion altar and magic mirror models at their textures

content-author: models/block/arcane_stone_block.json names block/arcane_stone_block_all, magic_mirror.json names block/magic_mirror_all, and infusion_altar.json names infusion_altar_front/back/left/right/bottom. None of these files exist. Use arcane_stone_block, magic_mirror (magic_mirror_linked for the linked item) and infusion_altar_side_left (sprite 52) / infusion_altar_side_right (sprite 53). The altar needs one model per part, each with its quarter of the 32x32 infusion_altar_top for top and bottom, and sides as in the contract's part_faces; its blockstate has only one variant now.

## Resolution

### 2026-12-28T07:35:06Z · @conductor

Done since, or the same as another issue or ticket (tc3-content-loose-2, tc3-models-a, tc3-models-b, tc3-fixes-a).
