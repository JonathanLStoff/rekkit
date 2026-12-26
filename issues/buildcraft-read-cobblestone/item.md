---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: read the cobblestone, stone, iron, void and sandstone liquid pipe constructors

Their flowRate and travelDelay are assumed to be the defaults 10 and 12. The ticket names only the wooden, gold and emerald rates, so the other constructors should be checked.

## Comments

### 2026-12-24T23:37:01Z · @conductor

Read in the Java 2026-12-24: flow 10 and delay 12 for all but gold and emerald (40 and 4).
