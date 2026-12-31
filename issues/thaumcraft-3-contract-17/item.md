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

# thaumrust_3: contract-check reports 'build' for the four multiblocks of the outline

planning/mods/thaumrust_3.features.json lists Infernal Furnace, Infusion Workbench, Node Magnet and Research Table without a build. The line stays for Infernal Furnace although infernal_furnace.json now has a multiblock with the same id, name and a build, so the contract file's entry does not seem to be merged over the outline's. Either merge them or drop the outline entries once a contract has them.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
