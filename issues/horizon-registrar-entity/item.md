---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: Registrar::entity_tick_each rustdoc says projectiles do not fire entity_tick_pre

creatures/projectile_targets.rs:286 fires it for the projectile list; the doc at horizon-mod-vocab/src/parts/entities.rs:324 is out of date and misleads.
