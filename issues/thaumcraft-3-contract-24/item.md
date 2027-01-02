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

# thaumrust_3: contract-check reports multiblock 'Infernal Furnace': 'build'

The line is assigned to content-author but names no content file, so contract-check cannot be clean for this block. The contract has build.layers and key; contract A's test-smith traced it to the outline's own multiblock entries, and it prints for the other outline multiblocks too.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
