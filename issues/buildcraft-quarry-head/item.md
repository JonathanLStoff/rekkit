---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: quarry head start position is a guess

The Java headPos fields have no initialiser, and the first move depends on where the arm starts; the quarry block was used. Confirm against the original arm placement.

## Comments

### 2026-12-24T23:37:01Z · @conductor

Read in the Java 2026-12-24: a head outside the box starts at (xMin + 1, y + 2, zMin + 1); dig() does that.
