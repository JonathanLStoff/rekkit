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

# fleet-task brief for contract tickets omits the Java and the contract format

The brief promises the Java source, new-file template and contract format, but this one had only the ticket, outline and spec section, so extra turns went on fetching them.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
