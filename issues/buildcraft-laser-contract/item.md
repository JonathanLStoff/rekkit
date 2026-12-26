---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: laser contract says facing none but the Java uses block meta for facing

The search box and beam head depend on the facing; the glue must supply it at placement.

## Comments

### 2026-12-24T23:37:02Z · @conductor

The laser stands on the side it was put against (all six ways); the contract says so now.
