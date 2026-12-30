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

# fleet-task shows writer B the other writer's contract entry and scenario names

The brief of thaumcraft-3-crystal-2 (contract B) printed shape, faces and renderer notes that the outline does not hold, and '30 scenario(s) already in the contract for these' with their names. Two writers must not see each other's work; for a contract_b ticket the brief should print only the outline.

## Resolution

### 2026-12-28T03:15:23Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
