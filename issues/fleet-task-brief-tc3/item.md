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

# fleet-task brief for contract tickets lacks the contract format

The test-smith role file says the brief holds the contract format when the ticket writes one; this brief did not, so it had to be fetched with make contract-check SCHEMA=1. It also left out the Java of BlockTable's drops, TileMagicWorkbench and the crafting slot.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
