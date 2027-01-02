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

# fleet: the brief of a contract B ticket shows the other contract's scenario names

make fleet-task for thaumcraft-3-mirrors-2 printed '18 scenario(s) already in the contract for these' with their titles, though the second writer must not see the first one's work. It should be left out of the briefs of contract_b tickets.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
