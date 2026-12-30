---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# horizon: let a mod read a projectile's owner from EntityRef

I found no such call in horizon-mod-api; suggested EntityRef::projectile_owner(&dyn ServerHost) -> Option<EntityRef>. The whirlwind needs it to return shots to the shooter and to spare the holder's own.
