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

# fleet-task: a contract_b writer's brief shows writer A's scenario titles and facts

The brief of thaumcraft-3-arcane-16 printed 12 scenario titles and merged fields from the other copy, which breaks the two-blind-writers rule of planning/test-plan.md. It should show only the features.json entry when the ticket's files are in contract_b.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
