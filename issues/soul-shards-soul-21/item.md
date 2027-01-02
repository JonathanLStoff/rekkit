---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-3-2
closed: 2026-12-28
closed_by: conductor
---

# soul_shards: the soul crystal item has no visible model

items/soul_crystal.json points at block/soul_crystal, whose model has only a particle texture and no elements, so the item should draw nothing. BRSoulTower#renderInventoryBlock draws the same crystal (turned 90 degrees about y, moved by -0.5, -1, -0.5). It needs a minecraft:special item model in content and a renderer in crystal.rs's register_special_model_renderer, which is still an empty stub; this ticket asked only for block_entity_submit.

## Resolution

### 2026-12-28T17:54:09Z · @conductor

Fixed by soul-shards-soul-12: the item is drawn by the same three cubes. Not seen in the game yet; soul-shards-play looks at it.
