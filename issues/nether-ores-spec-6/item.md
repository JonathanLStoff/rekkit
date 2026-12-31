---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: nether-ores-8
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores spec: Saltpeter row lacks thermal_rustpansion:niter_dust

The ticket says the port falls back to niter_dust; the spec table 'Drop items from other mods' lists only railcraft:saltpeter. Also the Java takes the first ore dictionary entry registered (Ores.java:196-201), so railcraft-first is a port decision to record.

## Resolution

### 2026-12-28T01:49:38Z · @conductor

niter_dust and the railcraft-first port decision are in the spec.
