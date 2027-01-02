---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# contract-check calls the block-placement scenarios placeholders although they read expect_block at the placed cell

the scenario 'devnull places the block it holds on a stone face' reads [0,1,0] stone, which changes only when the block works; the checker's rule for expect_block on a cell placed by use needs checking

## Resolution

### 2026-12-30T00:42:39Z · @conductor

Known rule of the checker: read the cell with expect_blocks, or with a regex that holds a [. In planning/mods/openblocks.steps.md.
