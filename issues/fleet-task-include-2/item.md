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

# fleet-task: include the contract format in contract_b briefs

The test-smith role says the brief has the contract format when the ticket writes one. This one did not, so it took extra reads of the schema, harness.md and other mods' contracts.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
