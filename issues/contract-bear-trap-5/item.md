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

# contract bear_trap: 'positioned ~.5 ~ ~.5' is half a block off

The harness's {x} {y} {z} after `positioned` are already the middle of the block, so the extra half points at a corner and the cow is not found although it stands at the exact middle.

## Resolution

### 2026-12-30T04:54:21Z · @conductor

Extra half block removed; the held cow is found (rs1). No other contract has it (lint_steps.py).
