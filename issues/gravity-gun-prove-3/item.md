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

# gravity_gun: prove a launched fireball flies on in the game

No proof result was found, so try_launch only pushes the fireball. Play 'L2 a launched fireball flies on to a wall 24 blocks away' and 'L2 launch B: a fireball at rest is launched and blows up at a dirt wall 24 blocks away' once the keys call try_launch. If they fail, file 'horizon: no call sets a fireball's acceleration': the original sets it to velocity / 8, y / 8 - 0.03 (EntityHelper#tryThrow, lines 360-365).

## Resolution

### 2026-12-29T04:31:12Z · @conductor

Both launch scenarios with a fireball passed in the live suite ggd: it flies on and blows up at the wall 24 blocks away.
