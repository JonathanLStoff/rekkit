---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: native copper, tin, silver and lead clusters lack their aspects when the metal exists

Config:2882, 2910, 2938 and 3051 give them metal 12, rock 2 and life 4 / crystal 4 / exchange 4 / void 4 once the ingot is in the ore dictionary. own.json gives all four metal 1, and the contract has native_copper_cluster among the plain entries of own items. Vanilla copper always exists now, so copper needs a decision and perhaps a contract change; the other three depend on another mod's ingot, which the table format cannot express.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket o3-smelting-bonus (its text names this issue).
