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

# thaumrust_3: add the not_flat placement to the ore and cinderpearl placed features

For the content-author, to land together with tc3-flat-worlds: append {"type": "thaumrust_3:not_flat"} as the LAST placement (tests index the first ones) in content/data/thaumrust_3/worldgen/placed_feature/ ore_cinnabar.json, ore_amber.json, ore_infused_stone.json and cinderpearl_patch.json. Until then a flat world with its features on gets these ores twice (feature and native) and grows cinderpearl, which ThaumcraftWorldGenerator#generateSurface:128 forbids. Then add a test in hooks/src/glue/worldgen/flat.rs that all four files name the placement, and check a flat world in the game with features on and off.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

In the ticket tc3-flat-worlds.
