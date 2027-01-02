---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: rerun the texture checks once the logs and leaves are registered

contract-check and check-mods did not report these blocks' missing textures while their models named absent files, so their pass says nothing about these blocks until they are registered.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
