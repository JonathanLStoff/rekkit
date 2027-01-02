---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: gravity-gun-3-2
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: play holding in the game for the kinds the engine proofs never covered

The proofs of entities-wiring were not run (gravity-gun-hook report), and hold.rs is written without them. Once other-keys calls try_grab and drop, hold and drop a boat, minecart, item frame, primed TNT, vanilla falling block, fireball and a second player. Look for: a kind that stays where it is (entity_set_velocity refused, no fallback is written), a fireball that drifts while held or does not fly on when dropped, and a falling block that lags or jitters. File each failure as horizon: with the kind named.

## Resolution

### 2026-12-29T04:31:12Z · @conductor

All kinds the contract names were held and dropped live (suite ggd). A second player cannot be had in the harness: the two grabablePlayers scenarios stay skipped, for a person to check.
