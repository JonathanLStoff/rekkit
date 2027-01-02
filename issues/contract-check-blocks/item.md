---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# contract-check: blocks drawn by a renderer are reported as drawing nothing

autoanvil, vacuumhopper, cannon, grave, tank, fan, paintmixer and others: the block model is empty on purpose.

## Resolution

### 2026-12-31T00:39:35Z · @conductor

Done in 4deb1ec9b: a contract whose faces say drawn by the original's code is not asked for a block model.
