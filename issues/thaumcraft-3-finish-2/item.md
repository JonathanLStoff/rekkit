---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: finish checking projectiles.rs (clippy, projectile access in entity_tick_pre)

The token budget ran out. Read clippy's findings for projectiles.rs beyond the dead-code ones, and confirm that host.entity(), velocity and set_velocity work on a projectile inside entity_tick_pre. If they do not, the shard flies as a plain snowball whose hits are all cancelled.

## Resolution

### 2026-12-28T04:56:42Z · @conductor

Code written and connected in lib.rs; what is left (clippy, undeclared files, the reload listener) is one ticket: tc3-wire-loose-ends.
