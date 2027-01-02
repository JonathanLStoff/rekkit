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

# fleet-task shows a contract B writer the other copy's fields and scenario titles

The brief of thaumcraft-3-warded-2 printed shape, faces, notes and 14 scenario titles from the contract for warded_jar and brain_in_a_jar, although the ticket forbids reading the other copy. For a contract_b ticket the section should show the outline entry only, or the two writers are not independent.

## Resolution

### 2026-12-28T03:15:23Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
