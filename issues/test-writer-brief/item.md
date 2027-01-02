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

# Test-writer brief lacks the contract format, and contract-check cannot check contract_b

The brief should include the format (make contract-check SCHEMA=1) and the scenario steps table, but the contract_b ticket had neither. The ticket also asks that make contract-check lists nothing missing in this copy, yet the command reads only <id>.contract; it needs an option for copy B.

## Resolution

### 2026-12-28T03:15:23Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
