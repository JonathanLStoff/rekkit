---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: achingly-humdrum-wall
---

# rustbm: which client code sends railgun mount packet id 2

BlockTurret only calls onActivated on IBlockActivate tiles, and no turret tile implements it, so right-click never mounts or dismounts the railgun; mounting needs a sender, which is not in the sentry_turrets files.
