---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: contract-check calls the jar of essentia 'placed on stone ... 24 Fire' scenario a placeholder

For the test-smith: it says the scenario right-clicks [0, 1, 0], where no step placed a block. The jar there is put down by the scenario's own use of the jar item on [0, 0, 0], so either the checker must know that or the scenario must be written differently.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
