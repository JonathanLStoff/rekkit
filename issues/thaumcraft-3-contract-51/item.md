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

# thaumrust_3: contract-check still finds model problems on arcane_alembic, crucible, infernal_furnace and both saplings

'a vanilla or unknown model' for the alembic, crucible and infernal furnace; 'the model draws nothing there' on all six faces of greatwood_sapling and silverwood_sapling (possibly the check not understanding a cross model). Outside this ticket.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
