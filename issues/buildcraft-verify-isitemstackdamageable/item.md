---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: verify isItemStackDamageable (f()) meaning in TileAutoWorkbench

auto_workbench treats f() as max damage > 0 from its name; confirm against the 1.2.5 ItemStack before the glue relies on it.

## Comments

### 2026-12-24T23:37:01Z · @conductor

Read in the Java 2026-12-24: f() is damageable and k() its most damage: a spent container is lost, any other goes back in its slot, as leftover().
