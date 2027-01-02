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

# thaumrust_3: firebat scenario 'a summoned one bites what hurt it' likely hits for too little

Its damage of 1 is refused while the bat hurts itself for 2 each tick (EntityFireBat.java:153-156, and 221-231 for the hit). Try 3 instead of 1 in the game before changing the contract (test-smith's file).

## Resolution

### 2026-12-29T02:22:40Z · @conductor

Done by a later ticket or contract change; the gate passes.
