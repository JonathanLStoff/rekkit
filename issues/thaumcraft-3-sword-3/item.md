---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: Sword of the Zephyr sweep and own-wolf scenarios fail

With and without this ticket's change: '$pig was never saved' in the sweep scenario; in the wolf and golem one $mine is 8 where 200 is expected, and $g0/$g1 were never saved. Not looked into; the unsaved values suggest the scenario's setup, at least in part.

## Resolution

### 2026-12-29T06:55:42Z · @conductor

Every zephyr sword scenario of the contract has passed in the game.
