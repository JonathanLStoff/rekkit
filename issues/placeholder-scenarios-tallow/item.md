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

# Placeholder scenarios in the tallow_golem and frost_shard contracts

contract-check (test-smith) flags four tallow_golem [b] scenarios that right-click [0, 0, 1] with no block placed, and the frost_shard scenario 'breaks glass and leaves, not dirt or stone [b]', as proving nothing.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
