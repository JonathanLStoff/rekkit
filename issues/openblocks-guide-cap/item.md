---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# openblocks guide: cap the box size (no upper bound on axis values)

TileEntityGuide.incrementHalfAxis modifies without a cap; generateShape on a huge box freezes. Cap value is a decision (not in the Java).

## Resolution

### 2026-12-29T23:08:00Z · @issuectl

Decided: setting guide.maxHalfAxis, default 64, at most 128 (guide.md).
