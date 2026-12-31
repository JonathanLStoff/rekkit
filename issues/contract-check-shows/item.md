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

# contract-check shows a contract B writer the other copy's scenario names

The B ticket asks for make contract-check to list nothing missing in this copy, but the command reads only <id>.contract and prints its scenario names. That breaks the two writers' independence and never checks copy B. An option to check <id>.contract_b would fix both.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
