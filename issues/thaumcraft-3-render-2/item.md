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

# thaumrust_3 render_devices: draw the hungry chest's lid

The block model has the lid and knob baked in, so the lid does not move. The renderer should draw them turned by glue::blocks::hungry_chest::LIDS.openness(&pos, partial) quarter turns (already eased, TileChestHungryRenderer:48-51); the block model in the world should then lose lid and knob while the item keeps them.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket be1-render-devices (its text names this issue).
