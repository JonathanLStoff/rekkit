---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# glue/mod.rs: call meteor::tick(host, level) on each level tick and meteor::stopped(host) on server stop

Shared file; without the tick a meteor never falls and no impact is laid. projectile::tick is wired the same way.
