---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: balkons-weaponmod-3-2
---

# horizon: count down use_duration for mod items that carry blocks_attacks

Needed for: weapons raised as a block for a fixed time (the guns' reload steps). Missing: Game::mod_use excludes a stack with blocks_attacks, so its use never runs out and living_entity_use_item_finish never fires, although the use_duration doc does not say so. Workaround: the guns carry no blocks_attacks and halve the blow in living_shield_block.
