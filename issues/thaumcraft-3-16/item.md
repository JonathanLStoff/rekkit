---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the 16 warded stones have no block JSON; then register them for warding

content/data/thaumrust_3/horizon/block has no <colour>_warded_stone.json (blockstates, models, loot tables and recipes exist). Until then they are not in the game, and the scenarios with warded stone (warding: /fill, 'warding B', and those of each stone) cannot pass. When added, the test the_blocks_asked_for_are_those_the_content_defines in src/warding.rs fails on purpose: use BLOCKS for DEFINED in hooks/src/glue/blocks/warding.rs and remove DEFINED with its test. Both must be in one change.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

In the ticket bl-warded-stone,bl-content-warded3.
