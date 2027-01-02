---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: anvil repair of the Sword of the Zephyr with thaumium fails its scenarios

Both anvil scenarios fail with and without this ticket's change: the result slot 302 is empty, and in the [b] one the damage stays 1000 where 625 is expected. Cause not found; the item JSON does have minecraft:repairable with thaumium_ingot.

## Resolution

### 2026-12-28T23:28:24Z · @conductor

Settled 2026-12-28: fixed in the code or the contract and replayed, or a duplicate of another open issue.
