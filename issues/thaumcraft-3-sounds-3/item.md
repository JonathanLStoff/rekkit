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

# thaumrust_3: sounds contract scenario has no expect step

make contract-check MOD=thaumrust_3 OWNER=content-author fails only on this: 'sounds: each of the 26 plays without an error in the log [b]' checks nothing. Scenarios are the test-smith's, not content-author's.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
