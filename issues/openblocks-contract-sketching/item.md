---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# openblocks contract: sketching_pencil.json names the item without its namespace in expect_slot

`expect_slot` compares the whole id, so the short name never matches: the run shows slot 0 holding openblocks:sketching_pencil with the right count and still fails. The item regex must be openblocks:sketching_pencil. The item's data is right (counts as the scenario wants).

## Resolution

### 2026-12-30T02:43:42Z · @conductor

Corrected, with 15 more of the same kind in five files; the rule is in openblocks.steps.md.
