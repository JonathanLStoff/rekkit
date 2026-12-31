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

# fleet-task: do not print writer A's scenario names in a contract B brief

The brief for thaumcraft-3-warded-6 listed all 30 scenario names from the other writer's copy under 'already in the contract for these', which tells writer B what A tests and weakens the two-writer check.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
