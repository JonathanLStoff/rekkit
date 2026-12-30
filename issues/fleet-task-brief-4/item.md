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

# fleet-task brief for a contract ticket lacks the contract format

The test-smith role says the brief holds the contract format when the ticket writes a contract; this one did not, nor the crafting slot, wand slot and forming code, so they had to be fetched.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
