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

# fleet-task: include the contract format in briefs for contract_b tickets

The test-smith role says the brief has the contract format when the ticket writes one; this brief had none, so it had to be fetched with contract-check SCHEMA=1 and from planning/harness.md.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
