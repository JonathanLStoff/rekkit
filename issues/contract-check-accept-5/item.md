---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# contract-check: accept minecraft:block/cross models

Contracts with shape cross and faces all report 'the model draws nothing there' on all six faces for shimmerleaf, cinderpearl, greatwood_sapling and silverwood_sapling. Inline cross elements clear the four sides but then fail the shape check, and up and down can never pass: a cross has no such faces.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Done since, or the same as another issue or ticket (tc3-format, tc3-content-loose-3, tc3-models-c, tc3-recipes-rest).
