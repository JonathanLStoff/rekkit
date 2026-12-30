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

# thaumrust_3: put jar_liquid in a block atlas and use it for the jar of essentia item

The original liquid (ss_world.png#18) is only textures/animated/jar_liquid.png, which is in no atlas. models/item/jar_of_essentia_liquid.json therefore uses minecraft:block/water_still, as the placed jar falls back to in render_essentia.rs (LIQUIDS). Once textures/block/jar_liquid.png exists, change the two texture lines of that model.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-content-loose-5.
