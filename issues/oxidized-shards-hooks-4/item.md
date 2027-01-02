---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-4
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards hooks: give Place::is_flat and Place::is_bat_season real readings

Both default to false, so the superflat 1 in 4 for slimes and the bat season never apply in the game. is_bat_season should pass the computer's local month and day to spawn_rules::is_bat_season. Once implemented, drop the three defaults in the trait so a reading cannot be forgotten.

## Resolution

### 2026-12-28T19:43:34Z · @conductor

Part of oxidized-shards-fix-cage-hooks, details noted there.
