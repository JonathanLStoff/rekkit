---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:sentry_turrets-seat
- mod:icbm
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@icbm-contracts-sentry', '@icbm-contracts-sentry-2']
---

# rustbm: Turret seat entity

Register the turret_seat entity (id 57, tracking 50, update 5, velocity on, size 1.0 by 0.5, mount offset 0.25). Spawn data carries the controller position and sit flag; dies when its turret is gone. Not saved. Done: make contract-check clean for turret_seat; its level 1, 4 and 5 scenarios pass.

Size: ~80k tokens.
Covers: turret_seat
Read first: spec Sentry turrets: turret seat
Java: EntityFakeMountable#j_, EntityFakeMountable#writeSpawnData, EntityFakeMountable#readSpawnData, EntityFakeMountable#shouldRiderSit
Files: mods/icbm/hooks/src/glue/sentry/seat.rs
