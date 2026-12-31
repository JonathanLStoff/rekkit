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

# content-gen puts research_notes and discovery back in the thaumrust_3 creative tab

Reported by the earlier agent (seen twice): the next make content-gen MOD=thaumrust_3 undoes the removal. It needs a way for a contract to say an item is in no tab.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
