---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: confirm SafeTimeTracker.markTimeIfDelay semantics

tick uses now >= last_work + delay; the tracker class was not read

## Comments

### 2026-12-24T23:37:01Z · @conductor

Read in the Java 2026-12-24: marks and answers true once last + delay <= now; a clock that went back only resets the mark. laser.rs does that; the others need only the cadence.
