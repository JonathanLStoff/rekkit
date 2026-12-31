---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 e2e_actions.json: check the draft entry for arcane_alembic

The generated entry (still marked draft) uses the alembic on lava, stone and the crucible. BlockCrucibleItem#a:25-91, as cited in the contract, places it only on a crucible's side, so the lava and stone targets should place nothing. Not edited: the file is outside this ticket.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
