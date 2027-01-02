---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: the wizard villager never restocks his offers

He has no work block (villager.rs:37-50) and the engine restocks only at a job site (lobotomy.rs:320-331, villager_brain.rs:1880), so after 7 uses an offer is gone for good. Decide how he refills, and whether he should reach all 9 kinds instead of 5.

## Resolution

### 2026-12-29T08:22:55Z · @conductor

Taken up in a tc3-fix-* or tc3-recheck-* ticket.
