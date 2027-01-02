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

# gravity_gun: holding a player needs another call than entity_set_velocity

grabablePlayers is 1 by default, but the doc of entity_set_velocity says it returns false for a player, so held::move_to_hold_point returns false for one. entity_displace is documented to move a connected player with collision; try it for held players in the same game run as the proofs. Not tested.

## Resolution

### 2026-12-28T19:44:39Z · @conductor

Held players move by player_set_velocity (hold.rs). No second player in the harness, so a person tries it.
