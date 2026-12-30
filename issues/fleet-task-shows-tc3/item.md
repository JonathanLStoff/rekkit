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

# fleet-task shows contract writer B the facts and scenario names of writer A

The brief of a contract_b ticket prints the outline merged with thaumrust_3.contract (shape, faces, gui, energy) and 'scenario(s) already in the contract for these' with their names and numbers. The two writers must not see each other's work; for a contract file ticket, print only the outline.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
