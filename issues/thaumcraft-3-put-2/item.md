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

# thaumrust_3: put the placement thaumrust_3:not_flat into cinderpearl_patch, ore_cinnabar, ore_amber and ore_infused_stone

Content-author's files: mods/thaumrust_3/content/data/thaumrust_3/worldgen/placed_feature/{cinderpearl_patch,ore_cinnabar,ore_amber,ore_infused_stone}.json. Add {"type": "thaumrust_3:not_flat"} as the first entry of each "placement" list. Without it a flat world with features on grows cinderpearl (generateSurface line 128 keeps it out) and gets each ore from both the biome modifier and the native step. tc3-flat-worlds is not done until this is.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

In the ticket tc3-flat-worlds.
