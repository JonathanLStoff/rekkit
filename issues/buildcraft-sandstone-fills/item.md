---
created: 2026-12-24
updated: 2026-12-24
type: feature
status: done
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: sandstone fills-only-from-pipes is kept by the glue, not by fill

liquid_kinds::pipes_only is true for sandstone, but LiquidPipe::fill cannot see the sender. The glue must only push into a sandstone pipe from a liquid pipe; a test of this belongs with the glue.

## Comments

### 2026-12-24T23:33:49Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
