---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: check the level ticks when Horizon splits a level into regions

Read in the engine, not seen in a game: runtime/regions.rs tick_region_phases says level_tick_post runs for the server's part and again for each region's part of a level. There the one aura store could be ticked per part, or a part skipped by last_tick when times are equal, and queues taken by a part that does not hold the chunk could be lost (magical_flowers, magical_trees, flux_goo, world_wands, tools' tries). Needs a game with regions active to confirm.

## Resolution

### 2026-12-28T20:24:19Z · @conductor

Now in ticket tc3-aura-regions.
