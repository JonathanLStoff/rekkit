---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: a summoned firebat hurt by a cow never bites it

Scenario 'firebat: a summoned one bites what hurt it for 2 plus damBonus [b]' failed in both of two runs: the cow stays at 200 health throughout. Cause not found: check whether /damage ... by the cow lands and firebat::hurt gets its id in source.causing, and whether the bat then keeps the cow as target. EntityFireBat.java:57-59, 78-80, 235-252.

## Resolution

### 2026-12-28T23:58:39Z · @conductor

In tc3-giant-size.
