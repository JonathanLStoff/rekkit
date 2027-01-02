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

# thaumrust_3: regeneration must place the placed feature thaumrust_3:ore_infused_stone

The chunk scenarios of ore_veins reach the veins through World_Regeneration, and glue/worldgen/regen.rs and queue.rs are still empty. With infused_stone on, call level.place_placed_feature at the chunk's corner; run it after infused::tick, which lists the biome keys.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

In the ticket o3-regen.
