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

# fleet brief: a contract B ticket prints contract A's entries and scenario titles

make fleet-task for thaumcraft-3-thaumium-2 merged planning/mods/thaumrust_3.contract/ into 'What the outline and contract say about it' and listed its 20 scenarios. The second writer is meant never to see them; for a contract_b ticket the brief should print the outline only.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
