---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: contract arcane_door scenarios with two doors aim at the second one from behind the first

'a linked key lets a stranger in, at its own door only' and 'an arcane door keeps its owner and its guests when its chunk reloads' failed in one run with 'no face of block is visible from here' and passed in the next. Add a tp in front of the door before each step on it: [1, 0, -0.5] for [1, 0, 1] and [4, 0, -0.5] for [4, 0, 1]. These steps were not played.

## Resolution

### 2026-12-29T01:29:02Z · @conductor

Contract corrected.
