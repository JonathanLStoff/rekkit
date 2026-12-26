---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: quarry 64x64 land-mark cap is not in the Java

Outline 3.1 says land marks give up to 64x64, but setBoundaries only falls back to the default when a side is under 3 or xSize*zSize>>8 reaches the chunk ticket depth. Check the spec text and the contract scenario.

## Comments

### 2026-12-24T23:37:01Z · @conductor

Read in the Java 2026-12-24: there is no 64 x 64 cap: marked land falls back to 11 x 11 x 5 under 3 across or when it needs more chunks than a ticket has. The spec no longer says who caps it at the quarry; the marker's own reach is 64.
