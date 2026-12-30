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

# Arcane worktable contract: container.0-8/9/10 and expect_slot 300-302 use two slot orders

Reported by the first agent: menu slot 300+k is the block's slot k, so the Java tile's indices (grid 0-8, output 9, wand 10) and the menu order (output, wand, grid) cannot both hold. For the test-smith.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
