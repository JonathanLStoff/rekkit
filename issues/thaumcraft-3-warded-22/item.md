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

# thaumrust_3: warded stone contract B scenarios are reported as placeholders

make contract-check reports three [b] scenarios per stone to the test-smith, for these six and most other colours: the wand and chunk-reload ones right-click [0, 0, 0] where no step placed a block, and in the piston one nothing it reads counts as a check.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
