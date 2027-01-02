---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: achingly-humdrum-wall
closed: 2026-12-28
---

# rustbm: turret_seat entity has no covering ticket

make fleet-tickets MOD=rustbm CHECK=1 reports that the entity turret_seat is in no ticket's covers; the owning slice (sentry_turrets) must list it.

## Resolution

### 2026-12-28T08:18:27Z · @issuectl

Covered: fleet-tickets CHECK is clean.
