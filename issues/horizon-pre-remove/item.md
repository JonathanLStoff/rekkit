---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: pre_remove_side_effects cannot read game rules, so a warded jar drops with block_drops off

The original drops the jar through dropBlockAsItem_do, which in 1.4.7 obeys doTileDrops (from memory of the game's code, not checked). LevelRandomHost offers no game_rule read, so the port always drops it.
