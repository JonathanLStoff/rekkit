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

# fleet-task: do not print the other writer's scenario names in a contract_b brief

The brief for this ticket listed the 24 scenario names already in the contract, which tells writer B what writer A tests. The two copies are meant to be independent.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
