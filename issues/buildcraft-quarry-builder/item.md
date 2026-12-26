---
created: 2026-12-24
updated: 2026-12-24
type: feature
status: done
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: quarry builder clear order and drops were not read

BptBuilderBlueprint was not read: the clear order in Area::cells and whether clearing a block drops its items are guesses.

## Comments

### 2026-12-24T23:37:01Z · @conductor

Read in the Java 2026-12-24: clear top down, then build bottom up; the robot sets cleared blocks to air without drops. The port does both.
