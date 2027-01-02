---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: add the frost shard's texture as textures/entity/frostshard.png

The renderer draws with thaumrust_3:entity/frostshard. The original is thaumcraft/resources/frostshard.png; asset-map.json has no entry for it and the mod has no textures/entity folder, so the shard would not be drawn.

## Resolution

### 2026-12-28T05:16:41Z · @conductor

Now one ticket: tc3-tex-entities.
