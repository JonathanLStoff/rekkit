---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: contract-check reports four outline multiblocks without a build

thaumrust_3.features.json lists infernal_furnace, infusion_altar ('Infusion Workbench'), node_magnet and research_table under multiblocks with only id, name and java, so make contract-check prints "multiblock '...': 'build'" for each. The builds are in the contract files; the outline entries need a build or to go.

## Resolution

### 2026-12-28T20:23:53Z · @conductor

Settled: contract-check and check-mods COMPLETE=1 pass; the harness and scenario faults named here are fixed.
