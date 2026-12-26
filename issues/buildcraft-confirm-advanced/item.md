---
created: 2026-12-24
updated: 2026-12-24
type: feature
status: done
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: confirm the advanced workbench crafts at most once per tick in practice

The original's while loop can craft several times in one tick when energy allows; Workbench::tick returns one craft per tick.

## Comments

### 2026-12-24T23:37:00Z · @conductor

Read in the Java 2026-12-24: the original loops, but takes laser power only below 500 MJ, so the store never reaches a second craft in one tick. One a tick is the same.
