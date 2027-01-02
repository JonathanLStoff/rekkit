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

# thaumrust_3: the Wand of the Apprentice's crafting recipe must give custom_data vis 0

A wand without a vis entry fills to its maximum on its first tick, as in the Java. The original crafts it at damage 50 (Config:1582), so it starts empty. Our wands have no damage, so the recipe result needs components minecraft:custom_data {vis: 0}. I found no recipe for this wand in the mod's data yet. The two 'starts with 0 vis' scenarios depend on it.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-recipes-rest.
