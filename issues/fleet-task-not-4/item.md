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

# fleet-task: do not show a contract B writer the scenario names of contract A

The brief of thaumcraft-3-research-19 lists 18 scenario names 'already in the contract', with expected numbers such as 'Weapon 10, Magic 14, Wind 4'. The two writers are meant to work without seeing each other's.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
