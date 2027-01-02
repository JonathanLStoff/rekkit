---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: check TileTank settle order across a column

settle goes bottom first; the original's per-tile tick order was not read

## Comments

### 2026-12-24T23:37:01Z · @conductor

Read in the Java 2026-12-24: each tank gives the one below all it can take, once a tick, as settle does.
