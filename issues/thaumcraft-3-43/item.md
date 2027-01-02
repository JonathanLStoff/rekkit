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

# thaumrust_3: 43 contract-check problems for content-author

Mostly "the model draws nothing there" (shimmerleaf, silverwood_sapling, nitor and others); also arcane_alembic, crucible, infernal_furnace and infusion_altar "vanilla or unknown model", the Node Magnet multiblock build, and a sounds scenario with no expect step. Not caused by this ticket's files; some may be natively drawn blocks the check does not know.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
