---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: turret platform and railgun place no multiblock fillers in the port

The brief lists the EMP tower and sentry/* as filler placers, but grep finds FILLER/cells only in launcher.rs, machine.rs and radar.rs; emp.rs and sentry/turret.rs place none. Check BlockTurretPlatform and the railgun Java (rustbm/sentry) for TileEntityMulti use; if they have one, the port is missing its fillers and their contracts need a filler scenario.
