---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: confirm the liquid trigger takes an item filter

TriggerLiquid's isTriggerActive was not read (the class name guess failed). Trigger::takes_filter assumes it does, like TriggerInventory. Read it once and fix takes_filter if not.

## Comments

### 2026-12-24T23:33:45Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
