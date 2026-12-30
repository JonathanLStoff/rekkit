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

# thaumrust_3 contract: greatwood_sapling bone meal scenario is a placeholder

make contract-check, for the test-smith: 'greatwood_sapling B: 16 bone meal do nothing [b]' (level 3) reads nothing that can change when the block works, so it passes for a block that does nothing.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
