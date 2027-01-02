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

# gravity_gun: run the three engine proofs in the game

Not done in gravity-gun-hook: a hook-engineer may not build or start the game, and the ticket asks for results from it. Needed: a throwaway trigger that calls held::move_to_hold_point every tick for a player and a chosen entity, a run with a boat, minecart, item frame, primed TNT and fireball (held, then given a launch velocity), and a look at how a held pig, minecart and block entity move on a client while the player turns. Remove the trigger afterwards; file each failure as horizon: with the kind named. The held.rs fallback and the later hold tickets depend on the answers.

## Resolution

### 2026-12-28T17:30:18Z · @conductor

Duplicate of gravity-gun-engine.
