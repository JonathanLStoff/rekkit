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

# fleet: the test-smith brief shows writer B the other writer's scenario titles

The brief of thaumcraft-3-flowers-2 lists '25 scenario(s) already in the contract for these' by title. The two writers must not see each other's work. The brief also leaves out the contract format it should include when the ticket writes one.

## Resolution

### 2026-12-28T03:15:23Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
