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

# fleet-task: include the contract format in the test-smith brief

The role file says the brief has the contract format when the ticket writes one, but this brief had only the Java and spec text. Its Java also left out ItemWandLightning, ItemWandFrost, ItemWandBasic and EntityFrostShard, which cost extra turns.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
