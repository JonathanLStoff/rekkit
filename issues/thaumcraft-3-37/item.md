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

# thaumrust_3: 37 contract-check problems for content-author outside the wizard

make contract-check MOD=thaumrust_3 OWNER=content-author fails on arcane_alembic, cinderpearl, crucible, greatwood_sapling, infernal_furnace, infusion_altar, jar_of_essentia, nitor, shimmerleaf, silverwood_sapling and a 'sounds' line. Those seen in the output are 'the model draws nothing there' (shimmerleaf, silverwood_sapling, jar_of_essentia icon). None is in this ticket's files.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
