---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks: scaffolding 'not climbable' scenario cannot fail

isLadder is read at the player's own cell, and a scaffolding is a solid cube, so a player pushing into it never climbs in either the original or a wrong port. Needs a ctl or harness read of isLadder.

## Resolution

### 2026-12-30T00:42:36Z · @conductor

The settle round of step 2 (contract-compare, one fresh writer per pair) closes it: contract-check keeps naming the attribute until a scenario covers it. A test that can fail: hold jump against its side and expect the height to stay under 1.5 blocks.
