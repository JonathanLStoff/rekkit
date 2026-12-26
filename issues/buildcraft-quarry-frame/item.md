---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: quarry frame origin uses the quarry height, not the box floor

initializeBluePrintBuilder passes this.m as the origin, so a land-mark box whose floor differs from the quarry height gets its frame at the quarry height. Kept as the original; confirm against the contract scenario.

## Comments

### 2026-12-24T23:41:31Z · @conductor

Read in the Java 2026-12-24: initializeBluePrintBuilder 560: the frame's origin has the quarry's own height. Kept.
