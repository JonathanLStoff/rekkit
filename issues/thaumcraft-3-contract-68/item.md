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

# thaumrust_3: contract-check still lists 36 content-author problems on other items and blocks

Not in this ticket. 'a vanilla or unknown model': block/arcane_alembic, block/crucible, block/infernal_furnace, block/infusion_altar. 'the model draws nothing there' on all six faces: cinderpearl, greatwood_sapling, nitor, shimmerleaf, silverwood_sapling. Also the contract entry multiblock 'Node Magnet': 'build', and the sounds scenario 'each of the 26 plays without an error in the log [b]', which has no expect step.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
