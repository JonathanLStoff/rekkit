---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: gravity-gun-3-2
closed: 2026-12-29
closed_by: conductor
---

# gravrust_gun: scenario 'a held chest sent to the Nether alone' uses a command the engine does not carry out

The scenario's /execute in minecraft:the_nether run tp never moves the block. /tp of the block to a tagged marker in the Nether, run from the Overworld without execute in, should move it by reading; try that form, or wait for the horizon fix.

## Resolution

### 2026-12-29T08:11:29Z · @conductor

The scenario now sends the chest to a marker in the Nether and passes.
