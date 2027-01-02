---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: check-mods COMPLETE=1 fails on 111 contract problems

74 are test-smith (the ones seen are placeholder scenarios, e.g. warded stones, nitor, shimmerleaf) and 37 content-author (the one seen: the Node Magnet multiblock contract's 'build'). None names magic_mirror, but they keep this ticket's check-mods condition from passing.

## Resolution

### 2026-12-28T20:23:53Z · @conductor

Settled: contract-check and check-mods COMPLETE=1 pass; the harness and scenario faults named here are fixed.
