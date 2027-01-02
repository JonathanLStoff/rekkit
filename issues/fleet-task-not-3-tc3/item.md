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

# fleet-task: do not print existing scenario titles in a contract writer's brief

The brief for contract B listed 20 scenario titles 'already in the contract for these' before this copy existed, apparently from writer A's copy. That undermines the two independent writers in planning/test-plan.md.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
