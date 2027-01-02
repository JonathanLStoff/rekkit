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

# fleet-task: do not print the first contract's scenario titles and fields to the contract_b writer

The brief of thaumcraft-3-warded-8 listed 25 scenario titles already in the contract for its blocks, and its outline entries may be merged with that contract's fields. The two writers are meant to work without seeing each other's copy.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
