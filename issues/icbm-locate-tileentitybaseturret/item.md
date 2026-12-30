---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: locate TileEntityBaseTurret canEntityBeSeen in the Java and port its barrel ray check

The look helper's canEntityBeSeen is not ported: make java-show found no member by that name, and the spec's barrel formula does not say whether yaw is in degrees. Check the outline for the real member and its units.
