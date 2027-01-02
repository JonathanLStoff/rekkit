---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: confirm where the wood store's perdition is applied

Pipe.updateEntity does not call the power provider update, so WoodPipe::tick applies the 1 MJ per 100 ticks fade itself. Confirm the Java call site (the power framework) and its order against the transport step.

## Comments

### 2026-12-24T23:41:31Z · @conductor

Read in the Java 2026-12-24: PowerProvider 87-88 takes 1 MJ every 100 ticks in update(), its default; the port fades the store at that pace.
