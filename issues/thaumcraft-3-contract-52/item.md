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

# thaumrust_3: contract errors in 'multiblock' and 'sounds' (test-smith)

contract-check fails on multiblock 'Node Magnet': 'build', and says the scenario 'sounds: each of the 26 plays without an error in the log [b]' checks nothing (no expect step). Both are reported under content-author, but contracts are the test-smith's.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
