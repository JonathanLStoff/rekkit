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

# thaumrust_3 contract B: arcane worktable output slot is 300 in one file and 309 in another

arcane_worktable.json clicks the output as 309 with the grid from 300; arcane_crafting.json and the new wands.json use 300. ContainerArcaneWorkbench.java:16-23 adds output, wand, then grid, which gives 300, 301, 302-310. One numbering must be settled before these run.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
