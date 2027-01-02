---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: gravity-gun-2-2
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: decide and test whether the supercharged distance pull takes ice

TickHandlerServer#playerTick takes only isBlockNormalCube, glass, glowstone, cake and TNT, and spec 2.5 says not ice; the port's rule 'a full cube or in #gravity_gun:pullable_shapes' would take ice, whose shape is a full cube, unless it is excluded.

## Resolution

### 2026-12-28T18:21:34Z · @conductor

No ice: the rule is block_state_solid_render or the pullable tag. Ice is neither.
