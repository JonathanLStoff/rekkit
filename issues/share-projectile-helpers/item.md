---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# Share the projectile helpers of projectiles.rs and golems/darts.rs

darts.rs repeats small private helpers of glue/entities/projectiles.rs (throw, for_engine, landing, first_hit, can_be_hit, state_name, draws), a file this ticket does not own. Make them pub(super) or move them to a common module.
