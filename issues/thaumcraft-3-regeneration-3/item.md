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

# thaumrust_3: regeneration grows greatwoods through place_placed_feature

glue/worldgen/regen.rs is empty. With the trees switch on it should call level.place_placed_feature with thaumrust_3:greatwood_tree at the chunk's corner, not place_feature: only the placed feature has the chunk roll, the flat world check and the biomes. The two flat world scenarios of world_generation need this.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

In the ticket o3-regen.
