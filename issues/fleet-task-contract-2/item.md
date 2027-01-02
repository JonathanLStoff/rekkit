---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# fleet-task: a contract B brief shows contract A's fields and scenario names

The brief for thaumcraft-3-native-2 listed sprite and max_stack values from the merged contract and the names of 10 scenarios already written, though the second writer must not see the first one's work. It also left out the contract format.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
