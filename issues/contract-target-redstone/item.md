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

# contract target: redstone wire without a block under it

The scenarios with a wire at [1,1,0] put nothing at [1,0,0], so the wire breaks at once. Add a stone there.

## Resolution

### 2026-12-30T04:54:22Z · @conductor

Stone put under the wire; passes (rs2).
